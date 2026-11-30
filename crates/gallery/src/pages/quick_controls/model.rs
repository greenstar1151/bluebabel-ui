#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Sample {
    Headphones,
    Earbuds,
    TravelHeadphones,
}

pub(super) struct SampleBattery {
    pub(super) label: &'static str,
    pub(super) level: Option<u8>,
}

impl Sample {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Headphones | Self::TravelHeadphones => "Headphones",
            Self::Earbuds => "Earbuds",
        }
    }

    pub(super) fn name(self) -> &'static str {
        match self {
            Self::Headphones => "Headset 01",
            Self::Earbuds => "Earbuds 01",
            Self::TravelHeadphones => "Travel headset",
        }
    }

    pub(super) fn modes(self) -> &'static [Mode] {
        match self {
            Self::Headphones | Self::TravelHeadphones => {
                &[Mode::Off, Mode::NoiseCancelling, Mode::Ambient]
            }
            Self::Earbuds => &[Mode::NoiseCancelling, Mode::Ambient, Mode::Adaptive],
        }
    }

    pub(super) fn batteries(self) -> &'static [SampleBattery] {
        match self {
            Self::Headphones => &[SampleBattery { label: "Headset", level: Some(82) }],
            Self::TravelHeadphones => &[SampleBattery { label: "Headset", level: None }],
            Self::Earbuds => &[
                SampleBattery { label: "Left", level: Some(82) },
                SampleBattery { label: "Right", level: Some(76) },
                SampleBattery { label: "Case", level: Some(45) },
            ],
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Mode {
    Off,
    NoiseCancelling,
    Ambient,
    Adaptive,
}

impl Mode {
    pub(super) fn label(self) -> &'static str {
        match self {
            Self::Off => "Off",
            Self::NoiseCancelling => "Noise cancelling",
            Self::Ambient => "Ambient",
            Self::Adaptive => "Adaptive",
        }
    }
}

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub(super) enum Response {
    Immediate,
    Delayed,
}

pub(super) struct QuickControls {
    pub(super) sample: Sample,
    connected: [bool; 3],
    pub(super) response: Response,
    pub(super) interrupted: Option<Mode>,
    confirmed: [Mode; 3],
    pending: Option<(u64, Mode)>,
    next_reply: u64,
}

impl Default for QuickControls {
    fn default() -> Self {
        Self {
            sample: Sample::Headphones,
            connected: [true, true, false],
            response: Response::Immediate,
            interrupted: None,
            confirmed: [Mode::Off, Mode::Ambient, Mode::Off],
            pending: None,
            next_reply: 0,
        }
    }
}

impl QuickControls {
    pub(super) fn is_connected(&self, sample: Sample) -> bool {
        self.connected[sample as usize]
    }

    pub(super) fn confirmed(&self) -> Mode {
        self.confirmed[self.sample as usize]
    }

    pub(super) fn pending(&self) -> Option<Mode> {
        self.pending.map(|(_, mode)| mode)
    }

    pub(super) fn select_sample(&mut self, sample: Sample) {
        if self.sample != sample {
            self.sample = sample;
            self.pending = None;
            self.interrupted = None;
        }
    }

    pub(super) fn set_connected(&mut self, connected: bool) {
        if self.is_connected(self.sample) != connected {
            self.interrupted = self.pending.take().map(|(_, mode)| mode);
            self.connected[self.sample as usize] = connected;
        }
    }

    /// Returns the reply to schedule when this request needs a timer.
    pub(super) fn request(&mut self, mode: Mode) -> Option<u64> {
        if !self.is_connected(self.sample)
            || !self.sample.modes().contains(&mode)
            || self.pending() == Some(mode)
        {
            return None;
        }
        self.pending = None;
        if mode == self.confirmed() {
            return None;
        }
        match self.response {
            Response::Immediate => {
                self.confirmed[self.sample as usize] = mode;
                None
            }
            Response::Delayed => {
                self.next_reply += 1;
                self.pending = Some((self.next_reply, mode));
                Some(self.next_reply)
            }
        }
    }

    /// A timer can fire after another request, a disconnect or a change of sample.
    pub(super) fn acknowledge(&mut self, reply: u64) -> bool {
        if let Some((expected, mode)) = self.pending
            && reply == expected
        {
            self.pending = None;
            self.confirmed[self.sample as usize] = mode;
            return true;
        }
        false
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn samples_offer_their_own_controls_and_retain_confirmed_values() {
        let mut controls = QuickControls::default();
        controls.request(Mode::Adaptive);
        assert_eq!(controls.confirmed(), Mode::Off);
        assert_eq!(controls.sample.batteries().len(), 1);
        controls.request(Mode::NoiseCancelling);
        assert_eq!(controls.confirmed(), Mode::NoiseCancelling);
        controls.select_sample(Sample::Earbuds);
        assert_eq!(controls.sample.batteries().len(), 3);
        assert_eq!(controls.confirmed(), Mode::Ambient);
        controls.request(Mode::Adaptive);
        assert_eq!(controls.confirmed(), Mode::Adaptive);
        controls.select_sample(Sample::Headphones);
        assert_eq!(controls.confirmed(), Mode::NoiseCancelling);
    }

    #[test]
    fn selecting_a_device_preserves_its_connection_and_missing_battery_reading() {
        let mut controls = QuickControls::default();
        controls.set_connected(false);
        controls.select_sample(Sample::TravelHeadphones);
        assert!(!controls.is_connected(controls.sample));
        assert_eq!(controls.sample.batteries()[0].level, None);
        assert_eq!(controls.request(Mode::Ambient), None);
        assert_eq!(controls.confirmed(), Mode::Off);
        controls.set_connected(true);
        controls.request(Mode::Ambient);
        controls.select_sample(Sample::Headphones);
        assert!(!controls.is_connected(controls.sample));
        controls.select_sample(Sample::TravelHeadphones);
        assert!(controls.is_connected(controls.sample));
        assert_eq!(controls.confirmed(), Mode::Ambient);
    }

    #[test]
    fn only_the_latest_delayed_reply_confirms_a_mode() {
        let mut controls = QuickControls { response: Response::Delayed, ..Default::default() };
        let first = controls.request(Mode::NoiseCancelling).unwrap();
        assert_eq!(controls.request(Mode::NoiseCancelling), None);
        let last = controls.request(Mode::Ambient).unwrap();
        assert!(!controls.acknowledge(first));
        assert_eq!(controls.confirmed(), Mode::Off);
        assert_eq!(controls.pending(), Some(Mode::Ambient));
        assert!(controls.acknowledge(last));
        assert_eq!(controls.confirmed(), Mode::Ambient);
        assert_eq!(controls.pending(), None);
        assert!(!controls.acknowledge(last));
    }

    #[test]
    fn disconnect_keeps_the_confirmed_mode_and_invalidates_the_old_reply() {
        let mut controls = QuickControls { response: Response::Delayed, ..Default::default() };
        let first = controls.request(Mode::Ambient).unwrap();
        controls.set_connected(false);
        assert_eq!(controls.interrupted, Some(Mode::Ambient));
        assert_eq!(controls.pending(), None);
        assert_eq!(controls.request(Mode::NoiseCancelling), None);
        assert_eq!(controls.confirmed(), Mode::Off);
        controls.set_connected(true);
        assert_eq!(controls.interrupted, None);
        let next = controls.request(Mode::Ambient).unwrap();
        assert!(!controls.acknowledge(first));
        assert!(controls.acknowledge(next));
    }

    #[test]
    fn an_old_sample_cannot_overwrite_the_current_request() {
        let mut controls = QuickControls { response: Response::Delayed, ..Default::default() };
        let first = controls.request(Mode::NoiseCancelling).unwrap();
        controls.select_sample(Sample::Earbuds);
        let next = controls.request(Mode::NoiseCancelling).unwrap();
        assert!(!controls.acknowledge(first));
        assert_eq!(controls.confirmed(), Mode::Ambient);
        assert!(controls.acknowledge(next));
    }
}
