//! A pattern counts presses, including the final press if it is held.
use std::collections::BTreeMap;
use std::time::{Duration, Instant};

use serde::{Deserialize, Serialize};

pub const UUID: &str = "opendeck.keylogic";
const MAX_PRESSES: u8 = 5;

#[derive(Clone, Copy, Debug, Deserialize, Serialize, PartialEq, Eq)]
pub struct Pattern {
	presses: u8,
	hold: bool,
}

#[derive(Deserialize, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Settings {
	gap_ms: u64,
	hold_ms: u64,
	// Child context indices are stable even when another child is removed.
	pub patterns: BTreeMap<u16, Pattern>,
}

impl Default for Settings {
	fn default() -> Self {
		Self {
			gap_ms: 300,
			hold_ms: 500,
			patterns: BTreeMap::new(),
		}
	}
}

#[derive(Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Change {
	GapMs(u64),
	HoldMs(u64),
	Assign { index: u16, pattern: Pattern },
}

impl Settings {
	pub fn add(&mut self, index: u16) -> bool {
		// Offer single, double and hold first, then the remaining combinations.
		let choices = [(1, false), (2, false), (1, true), (2, true)]
			.into_iter()
			.chain((3..=MAX_PRESSES).flat_map(|n| [(n, false), (n, true)]));
		for (presses, hold) in choices {
			let pattern = Pattern { presses, hold };
			if !self.patterns.values().any(|p| *p == pattern) {
				self.patterns.insert(index, pattern);
				return true;
			}
		}
		false
	}

	pub fn change(&mut self, change: Change) -> anyhow::Result<()> {
		match change {
			Change::GapMs(ms @ 50..=2000) => self.gap_ms = ms,
			Change::HoldMs(ms @ 100..=10000) => self.hold_ms = ms,
			Change::Assign { index, pattern } if (1..=MAX_PRESSES).contains(&pattern.presses) && self.patterns.contains_key(&index) => {
				anyhow::ensure!(!self.patterns.iter().any(|(&i, p)| i != index && *p == pattern), "Pattern already assigned");
				self.patterns.insert(index, pattern);
			}
			_ => anyhow::bail!("Invalid Key Logic setting"),
		}
		Ok(())
	}

	fn target(&self, presses: u8, hold: bool) -> Option<u16> {
		self.patterns.iter().find_map(|(&index, p)| (*p == Pattern { presses, hold }).then_some(index))
	}
}

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Sequence {
	#[default]
	Idle,
	Down {
		count: u8,
		hold_at: Option<Instant>,
	},
	Waiting {
		count: u8,
		until: Instant,
	},
	Held(u16),
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Input {
	Down,
	Up,
	Timeout,
}

#[derive(Debug, PartialEq, Eq)]
pub enum Dispatch {
	Tap(u16),
	Press(u16),
	Release(u16),
}

impl Sequence {
	pub fn deadline(self) -> Option<Instant> {
		match self {
			Self::Down { hold_at, .. } => hold_at,
			Self::Waiting { until, .. } => Some(until),
			_ => None,
		}
	}

	pub fn advance(&mut self, settings: &Settings, input: Input, now: Instant) -> Vec<Dispatch> {
		let mut events = Vec::new();
		// A timer may be delayed behind the profile lock. Resolve its deadline
		// before interpreting an edge so a late release still counts as a hold.
		match *self {
			Self::Waiting { count, until } if now >= until => {
				events.extend(settings.target(count, false).map(Dispatch::Tap));
				*self = Self::Idle;
			}
			Self::Down { count, hold_at: Some(at) } if now >= at => {
				if let Some(index) = settings.target(count, true) {
					events.push(Dispatch::Press(index));
					*self = Self::Held(index);
				}
			}
			_ => {}
		}

		match (*self, input) {
			(Self::Idle | Self::Waiting { .. }, Input::Down) => {
				let count = match *self {
					Self::Waiting { count, .. } => count + 1,
					_ => 1,
				};
				let hold_at = settings.target(count, true).map(|_| now + Duration::from_millis(settings.hold_ms.clamp(100, 10000)));
				*self = Self::Down { count, hold_at };
			}
			(Self::Down { count, .. }, Input::Up) => {
				if settings.patterns.values().any(|p| p.presses > count) {
					*self = Self::Waiting {
						count,
						until: now + Duration::from_millis(settings.gap_ms.clamp(50, 2000)),
					};
				} else {
					events.extend(settings.target(count, false).map(Dispatch::Tap));
					*self = Self::Idle;
				}
			}
			(Self::Held(index), Input::Up) => {
				events.push(Dispatch::Release(index));
				*self = Self::Idle;
			}
			_ => {}
		}
		events
	}
}

#[cfg(test)]
mod tests {
	use super::{Dispatch::*, Input::*, *};

	fn bindings(count: u16) -> Settings {
		let mut settings = Settings::default();
		for id in 1..=count {
			assert!(settings.add(id));
		}
		settings
	}

	fn play(settings: &Settings, inputs: &[(u64, Input)]) -> Vec<Dispatch> {
		let mut state = Sequence::Idle;
		let start = Instant::now();
		inputs.iter().flat_map(|(ms, input)| state.advance(settings, *input, start + Duration::from_millis(*ms))).collect()
	}

	#[test]
	fn only_ambiguous_taps_wait_for_the_gap() {
		let inputs = [(0, Down), (40, Up), (339, Timeout)];
		assert_eq!(play(&bindings(1), &inputs), [Tap(1)]);
		assert!(play(&bindings(3), &inputs).is_empty());
		assert_eq!(play(&bindings(3), &[(0, Down), (40, Up), (340, Timeout), (500, Timeout)]), [Tap(1)]);
		assert_eq!(play(&bindings(3), &[(0, Down), (40, Up), (339, Down), (340, Timeout), (380, Up)]), [Tap(2)]);
	}

	#[test]
	fn gap_is_measured_from_release_and_late_timers_do_not_merge_taps() {
		let mut config = bindings(3);
		config.change(Change::GapMs(125)).unwrap();
		assert_eq!(play(&config, &[(0, Down), (200, Up), (324, Down), (375, Up)]), [Tap(2)]);
		assert_eq!(play(&config, &[(0, Down), (200, Up), (325, Down), (375, Up), (500, Timeout)]), [Tap(1), Tap(1)]);
	}

	#[test]
	fn hold_fires_once_at_threshold_and_releases_without_a_tap() {
		let mut config = bindings(3);
		config.change(Change::HoldMs(750)).unwrap();
		let inputs = [(0, Down), (200, Down), (749, Timeout)];
		assert!(play(&config, &inputs).is_empty());
		assert_eq!(play(&config, &[(0, Down), (750, Timeout)]), [Press(3)]);
		assert_eq!(play(&config, &[(0, Down), (750, Timeout), (900, Timeout), (1100, Up), (1101, Up)]), [Press(3), Release(3)]);
		assert_eq!(play(&config, &[(0, Down), (750, Up)]), [Press(3), Release(3)]);
		assert_eq!(play(&config, &[(0, Down), (749, Up), (1049, Timeout)]), [Tap(1)]);
	}

	#[test]
	fn longer_patterns_consume_their_prefix() {
		let config = bindings(6);
		assert_eq!(play(&config, &[(0, Down), (50, Up), (120, Down), (620, Timeout), (630, Up)]), [Press(4), Release(4)]);
		assert_eq!(play(&config, &[(0, Down), (50, Up), (120, Down), (175, Up), (275, Down), (300, Up)]), [Tap(5)]);
		assert_eq!(play(&config, &[(0, Down), (50, Up), (120, Down), (175, Up), (275, Down), (775, Up)]), [Press(6), Release(6)]);
	}

	#[test]
	fn settings_round_trip_and_keep_child_indices_after_deletion() {
		let mut config = bindings(10);
		assert!(!config.add(11));
		config.patterns.remove(&1);
		assert!(config.add(12));
		assert_eq!(config.target(1, false), Some(12));
		assert_eq!(config.target(2, false), Some(2));
		assert!(
			config
				.change(Change::Assign {
					index: 2,
					pattern: Pattern { presses: 1, hold: true }
				})
				.is_err()
		);
		assert!(config.change(Change::HoldMs(0)).is_err());
		assert!(config.change(Change::GapMs(2001)).is_err());
		let mut saved: Settings = serde_json::from_value(serde_json::to_value(config).unwrap()).unwrap();
		saved.change(serde_json::from_str(r#"{"gapMs":150}"#).unwrap()).unwrap();
		assert_eq!(play(&saved, &[(0, Down), (20, Up), (170, Timeout)]), [Tap(12)]);
	}

	#[test]
	fn unmatched_prefix_has_no_fallback_action() {
		let mut config = bindings(1);
		config.change(serde_json::from_str(r#"{"assign":{"index":1,"pattern":{"presses":3,"hold":false}}}"#).unwrap()).unwrap();
		assert!(play(&config, &[(0, Down), (40, Up), (340, Timeout)]).is_empty());
	}
}
