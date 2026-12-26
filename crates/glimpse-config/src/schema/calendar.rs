use schemars::JsonSchema;
use serde::{Deserialize, Serialize};

/// Share your calendar events between the clock grid, day list and `next-event`.
/// You get events from 31 days back to 62 days ahead; browsing the clock moves that window, with a maximum span of 400 days.
/// Up to 512 events are kept, with 512 occurrences per recurring event and titles cut at 120 characters.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(default, deny_unknown_fields, rename_all = "kebab-case")]
pub struct Calendar {
    /// How often online and EDS calendars update, in seconds, unless a source sets its own
    /// interval. Local calendars update when their files change.
    pub poll_interval: u64,
    /// The calendars you read events from.
    pub sources: Vec<Source>,
}

impl Default for Calendar {
    fn default() -> Self {
        Self {
            poll_interval: 600,
            sources: Vec::new(),
        }
    }
}

/// One calendar to read. Its `type` decides which other keys it takes: `ical` for a calendar
/// file or online feed, `directory` for a folder of `.ics` files, or `eds` for the calendars of
/// an Evolution Data Server (EDS) compatible app, such as GNOME Calendar or Evolution.
#[derive(Debug, Clone, PartialEq, Eq, Deserialize, Serialize, JsonSchema)]
#[serde(
    tag = "type",
    deny_unknown_fields,
    rename_all = "kebab-case",
    rename_all_fields = "kebab-case"
)]
pub enum Source {
    /// One iCalendar document: an `https://` or `webcal://` feed, a local `.ics`, or a `file://`
    /// holding a one-line feed URL. A local one is watched; a remote one is fetched on
    /// `poll-interval`.
    Ical {
        /// A unique name for this calendar source.
        id: String,
        /// Your calendar feed URL or local file. To keep a secret feed URL out of shared config,
        /// use a `file://` path to a file containing the URL on one line.
        uri: String,
        /// What to call this calendar on screen. Unset falls back to `id`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// How often this online calendar updates, in seconds, instead of using the shared
        /// interval.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        poll_interval: Option<u64>,
        /// The color of the dot beside this calendar's events, such as `purple` or `#336699`.
        /// Unset takes the next color of a fixed palette, starting with green, yellow and
        /// purple; only calendars without a color count.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    /// A folder of `.ics` calendar files, read again when its files change.
    Directory {
        /// A unique name for this calendar source.
        id: String,
        /// Your folder of `.ics` files.
        uri: String,
        /// What to call this calendar on screen. Unset falls back to `id`.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// The color of the dot beside this calendar's events, such as `purple` or `#336699`.
        /// Unset takes the next color of a fixed palette, starting with green, yellow and
        /// purple; only calendars without a color count.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
    /// The calendars of an Evolution Data Server (EDS) compatible app, such as GNOME Calendar or
    /// Evolution, read on `poll-interval`.
    Eds {
        /// A unique name for this calendar source.
        id: String,
        /// The EDS calendars to read, each by its name or its EDS source UID. Unset reads every
        /// calendar that is enabled and selected in your calendar app. A calendar belongs to
        /// the first `eds` source that matches it.
        #[serde(default, skip_serializing_if = "Vec::is_empty")]
        calendars: Vec<String>,
        /// What to call these calendars on screen. Unset keeps each calendar's own name.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// How often these calendars update, in seconds, instead of using the shared interval.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        poll_interval: Option<u64>,
        /// The color of the dot beside these calendars' events, such as `purple` or `#336699`.
        /// Unset keeps each calendar's own color.
        #[serde(default, skip_serializing_if = "Option::is_none")]
        color: Option<String>,
    },
}

impl Source {
    pub fn id(&self) -> &str {
        match self {
            Self::Ical { id, .. } | Self::Directory { id, .. } | Self::Eds { id, .. } => id,
        }
    }

    pub fn name(&self) -> Option<&str> {
        match self {
            Self::Ical { name, .. } | Self::Directory { name, .. } | Self::Eds { name, .. } => {
                name.as_deref()
            }
        }
    }

    pub fn color(&self) -> Option<&str> {
        match self {
            Self::Ical { color, .. } | Self::Directory { color, .. } | Self::Eds { color, .. } => {
                color.as_deref()
            }
        }
    }
}

#[cfg(test)]
mod tests;
