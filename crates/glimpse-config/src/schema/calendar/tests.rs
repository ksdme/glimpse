use super::*;

fn sources(text: &str) -> Result<Vec<Source>, crate::ConfigError> {
    let dir = tempfile::tempdir().expect("a temporary directory");
    let path = dir.path().join("config.toml");
    std::fs::write(&path, text).expect("writes");
    crate::load_files(std::slice::from_ref(&path)).map(|config| config.calendar.sources)
}

fn refusal(text: &str) -> String {
    sources(text).expect_err("a refused source").to_string()
}

#[test]
fn a_feed_source_reads_every_key_it_takes() {
    let parsed = sources(
        "[[calendar.sources]]\nid = \"work\"\ntype = \"ical\"\nuri = \"https://example.com/a.ics\"\n\
         name = \"Job\"\npoll-interval = 900\ncolor = \"purple\"\n",
    )
    .expect("an ical source");

    assert_eq!(
        parsed,
        [Source::Ical {
            id: "work".to_owned(),
            uri: "https://example.com/a.ics".to_owned(),
            name: Some("Job".to_owned()),
            poll_interval: Some(900),
            color: Some("purple".to_owned()),
        }]
    );
}

#[test]
fn a_directory_source_reads_every_key_it_takes() {
    let parsed = sources(
        "[[calendar.sources]]\nid = \"local\"\ntype = \"directory\"\nuri = \"/tmp/cal\"\n\
         name = \"Mine\"\ncolor = \"green\"\n",
    )
    .expect("a directory source");

    assert_eq!(
        parsed,
        [Source::Directory {
            id: "local".to_owned(),
            uri: "/tmp/cal".to_owned(),
            name: Some("Mine".to_owned()),
            color: Some("green".to_owned()),
        }]
    );
}

#[test]
fn an_eds_source_needs_only_an_id() {
    let parsed = sources("[[calendar.sources]]\nid = \"gnome\"\ntype = \"eds\"\n")
        .expect("an eds source without a uri");

    assert_eq!(
        parsed,
        [Source::Eds {
            id: "gnome".to_owned(),
            calendars: Vec::new(),
            name: None,
            poll_interval: None,
            color: None,
        }]
    );
}

#[test]
fn an_eds_source_reads_every_key_it_takes() {
    let parsed = sources(
        "[[calendar.sources]]\nid = \"work\"\ntype = \"eds\"\ncalendars = [\"Work\", \"abc123\"]\n\
         name = \"Job\"\npoll-interval = 900\ncolor = \"purple\"\n",
    )
    .expect("an eds source with calendars");

    assert_eq!(
        parsed,
        [Source::Eds {
            id: "work".to_owned(),
            calendars: vec!["Work".to_owned(), "abc123".to_owned()],
            name: Some("Job".to_owned()),
            poll_interval: Some(900),
            color: Some("purple".to_owned()),
        }]
    );
}

#[test]
fn a_feed_or_directory_source_without_a_uri_is_refused() {
    for kind in ["ical", "directory"] {
        let refused = refusal(&format!(
            "[[calendar.sources]]\nid = \"a\"\ntype = \"{kind}\"\n"
        ));

        assert!(refused.contains("uri"), "{kind}: {refused}");
    }
}

#[test]
fn a_key_another_type_takes_is_refused() {
    let table = [
        ("eds", "uri = \"https://example.com/a.ics\"\n", "uri"),
        (
            "ical",
            "uri = \"/a.ics\"\ncalendars = [\"Work\"]\n",
            "calendars",
        ),
        (
            "directory",
            "uri = \"/tmp/cal\"\ncalendars = [\"Work\"]\n",
            "calendars",
        ),
        (
            "directory",
            "uri = \"/tmp/cal\"\npoll-interval = 900\n",
            "poll-interval",
        ),
    ];

    for (kind, keys, key) in table {
        let refused = refusal(&format!(
            "[[calendar.sources]]\nid = \"a\"\ntype = \"{kind}\"\n{keys}"
        ));

        assert!(
            refused.contains(&format!("unknown field `{key}`")),
            "{kind}: {refused}"
        );
    }
}

#[test]
fn an_unknown_key_type_or_missing_type_is_refused() {
    assert!(sources("[[calendar.sources]]\nid = \"a\"\ntype = \"eds\"\ncalendar = []\n").is_err());
    assert!(refusal("[[calendar.sources]]\nid = \"a\"\ntype = \"caldav\"\n").contains("caldav"));
    assert!(refusal("[[calendar.sources]]\nid = \"a\"\nuri = \"/a.ics\"\n").contains("type"));
}

#[test]
fn unset_keys_are_left_out_when_written() {
    let source = Source::Eds {
        id: "gnome".to_owned(),
        calendars: Vec::new(),
        name: None,
        poll_interval: None,
        color: None,
    };

    assert_eq!(
        toml::to_string(&source).expect("a source serializes"),
        "type = \"eds\"\nid = \"gnome\"\n"
    );
}

#[test]
fn every_type_names_its_shared_keys() {
    let feed = Source::Ical {
        id: "work".to_owned(),
        uri: "/a.ics".to_owned(),
        name: Some("Job".to_owned()),
        poll_interval: None,
        color: Some("purple".to_owned()),
    };
    let folder = Source::Directory {
        id: "local".to_owned(),
        uri: "/tmp/cal".to_owned(),
        name: None,
        color: None,
    };

    assert_eq!(
        (feed.id(), feed.name(), feed.color()),
        ("work", Some("Job"), Some("purple"))
    );
    assert_eq!(
        (folder.id(), folder.name(), folder.color()),
        ("local", None, None)
    );
}
