//! Deterministic events for the gallery's searchable trace.

use std::fmt::Write;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Category {
    Connection,
    Control,
}

impl Category {
    pub fn label(self) -> &'static str {
        match self {
            Self::Connection => "Connection",
            Self::Control => "Controls",
        }
    }
}

pub(super) struct Event {
    pub time: String,
    pub category: Category,
    pub device: &'static str,
    pub message: &'static str,
    sample_id: &'static str,
}

pub(super) fn sample() -> Vec<Event> {
    use Category::*;
    let sequence = [
        (0, Connection, "Connected"),
        (1, Connection, "Battery level received"),
        (3, Control, "Noise cancellation requested"),
        (5, Control, "Waiting for mode change"),
        (6, Control, "Noise cancellation confirmed"),
        (12, Connection, "Disconnected"),
    ];
    (0..40)
        .flat_map(|session| {
            let (device, sample_id) = if session % 2 == 0 {
                ("Headphones", "demo-hp-01")
            } else {
                ("Earbuds", "demo-eb-02")
            };
            sequence.map(|(second, category, message)| {
                let elapsed = session * 20 + second;
                Event {
                    time: format!("09:{:02}:{:02}", elapsed / 60, elapsed % 60),
                    category,
                    device,
                    message,
                    sample_id,
                }
            })
        })
        .collect()
}

#[derive(Clone, PartialEq, Eq)]
pub(super) struct Filter {
    pub query: String,
    pub connection: bool,
    pub controls: bool,
}

impl Default for Filter {
    fn default() -> Self {
        Self { query: String::new(), connection: true, controls: true }
    }
}

impl Filter {
    pub fn matches(&self, events: &[Event]) -> Vec<usize> {
        let query = self.query.trim().to_lowercase();
        events
            .iter()
            .enumerate()
            .filter(|(_, event)| {
                let included = match event.category {
                    Category::Connection => self.connection,
                    Category::Control => self.controls,
                };
                included
                    && (query.is_empty()
                        || [
                            event.time.as_str(),
                            event.category.label(),
                            event.device,
                            event.message,
                        ]
                        .iter()
                        .any(|text| text.to_lowercase().contains(&query)))
            })
            .map(|(i, _)| i)
            .collect()
    }
}

/// Copies exactly the visible rows, in display order. Identifiers require opt-in.
pub(super) fn report(events: &[Event], visible: &[usize], include_ids: bool) -> String {
    let mut out = String::from("Sample trace\nTime\tCategory\tDevice\tEvent");
    if include_ids {
        out.push_str("\tSample ID");
    }
    for &i in visible {
        let e = &events[i];
        write!(out, "\n{}\t{}\t{}\t{}", e.time, e.category.label(), e.device, e.message).unwrap();
        if include_ids {
            write!(out, "\t{}", e.sample_id).unwrap();
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn category_and_query_filter_the_same_rows() {
        let events = sample();
        let mut filter = Filter { query: " EarBuds ".into(), connection: false, controls: true };
        let visible = filter.matches(&events);
        assert_eq!(visible.len(), 60);
        assert!(
            visible
                .iter()
                .all(|&i| events[i].device == "Earbuds" && events[i].category == Category::Control)
        );
        filter.controls = false;
        assert!(filter.matches(&events).is_empty());
        assert_eq!(Filter::default().matches(&events).len(), 240);
    }

    #[test]
    fn report_copies_filtered_rows_in_order_with_optional_sample_ids() {
        let events = sample();
        let visible = [0, 6];
        let plain = report(&events, &visible, false);
        assert_eq!(plain.lines().count(), 4);
        assert!(!plain.contains("demo-"));
        assert!(plain.ends_with("09:00:20\tConnection\tEarbuds\tConnected"));
        let ids = report(&events, &visible, true);
        assert!(ids.contains("Sample ID"));
        assert!(ids.ends_with("demo-eb-02"));
    }
}
