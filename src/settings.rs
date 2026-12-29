// Copyright (c) vladkens | MIT License | https://github.com/vladkens/awake
//! The user's choices, in `NSUserDefaults` (the bundle's domain, or the executable's name when it
//! runs bare). What isn't stored is off, but the battery floor's level.

use objc2_foundation::{NSString, NSUserDefaults};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Settings {
  /// Awake as soon as the app starts.
  pub on_launch: bool,
  /// Only the system stays awake, the display sleeps as set (`caffeinate -i`).
  pub display_sleeps: bool,
  /// But not with the lid closed: an external display stays on.
  pub lid_display: bool,
  /// Locking the screen ends it.
  pub off_on_lock: bool,
  /// A timed session's time left beside the icon.
  pub show_left: bool,
  /// On battery below [`Settings::floor`] it ends.
  pub floor_on: bool,
  /// The charge, in percent: [`FLOOR_MIN`] to [`FLOOR_MAX`] by [`FLOOR_STEP`].
  pub floor: u32,
  /// Low Power Mode turning on ends it.
  pub off_in_low_power: bool,
  /// The power adapter unplugged ends it.
  pub off_unplugged: bool,
}

/// The battery floor's range and step, in percent: the slider's.
pub const FLOOR_MIN: u32 = 10;
pub const FLOOR_MAX: u32 = 90;
pub const FLOOR_STEP: u32 = 10;

/// Launch at login's name: macOS keeps it, not [`Settings`].
pub const LOGIN: &str = "launch-at-login";
const OFF_BELOW: &str = "off-below";

/// The window's settings as `awake set` names them: what each takes and does.
pub const NAMES: [(&str, &str, &str); 9] = [
  (LOGIN, "on|off", "Open Awake when you log in"),
  ("awake-at-launch", "on|off", "Turn Keep Awake on as Awake opens"),
  ("display-sleep", "on|off", "Let the display sleep: only the Mac stays awake"),
  ("lid-display", "on|off", "But keep it on with the lid closed"),
  ("off-on-lock", "on|off", "Turn off when the screen locks"),
  ("show-time-left", "on|off", "Show the time left beside the cup"),
  (OFF_BELOW, "10-90|off", "Turn off below this battery level, by tens"),
  ("off-in-low-power", "on|off", "Turn off in Low Power Mode"),
  ("off-unplugged", "on|off", "Turn off when unplugged"),
];

impl Default for Settings {
  fn default() -> Self {
    Self {
      on_launch: false,
      display_sleeps: false,
      lid_display: false,
      off_on_lock: false,
      show_left: false,
      floor_on: false,
      floor: 20,
      off_in_low_power: false,
      off_unplugged: false,
    }
  }
}

const ON_LAUNCH: &str = "activateOnLaunch";
const DISPLAY_SLEEPS: &str = "allowDisplaySleep";
const LID_DISPLAY: &str = "keepDisplayOnWithLidClosed";
const OFF_ON_LOCK: &str = "deactivateOnScreenLock";
const SHOW_LEFT: &str = "showTimeLeftInMenuBar";
const FLOOR_ON: &str = "batteryFloorEnabled";
const FLOOR: &str = "batteryFloor";
const OFF_IN_LOW_POWER: &str = "deactivateInLowPowerMode";
const OFF_UNPLUGGED: &str = "deactivateWhenUnplugged";

impl Settings {
  pub fn load() -> Self {
    let defaults = NSUserDefaults::standardUserDefaults();
    let flag = |key| defaults.boolForKey(&NSString::from_str(key));
    let floor = defaults.integerForKey(&NSString::from_str(FLOOR));
    let floor = u32::try_from(floor).ok().filter(is_floor).unwrap_or(Self::default().floor);

    Self {
      on_launch: flag(ON_LAUNCH),
      display_sleeps: flag(DISPLAY_SLEEPS),
      lid_display: flag(LID_DISPLAY),
      off_on_lock: flag(OFF_ON_LOCK),
      show_left: flag(SHOW_LEFT),
      floor_on: flag(FLOOR_ON),
      floor,
      off_in_low_power: flag(OFF_IN_LOW_POWER),
      off_unplugged: flag(OFF_UNPLUGGED),
    }
  }

  pub fn save(&self) {
    let defaults = NSUserDefaults::standardUserDefaults();
    let flag = |key, on| defaults.setBool_forKey(on, &NSString::from_str(key));
    flag(ON_LAUNCH, self.on_launch);
    flag(DISPLAY_SLEEPS, self.display_sleeps);
    flag(LID_DISPLAY, self.lid_display);
    flag(OFF_ON_LOCK, self.off_on_lock);
    flag(SHOW_LEFT, self.show_left);
    flag(FLOOR_ON, self.floor_on);
    defaults.setInteger_forKey(self.floor as isize, &NSString::from_str(FLOOR));
    flag(OFF_IN_LOW_POWER, self.off_in_low_power);
    flag(OFF_UNPLUGGED, self.off_unplugged);
  }

  /// Whether the display stays on with the Mac; `lid_closed` is `None` on a Mac without a lid.
  pub fn display_on(&self, lid_closed: Option<bool>) -> bool {
    !self.display_sleeps || self.lid_display && lid_closed == Some(true)
  }

  /// The value of one of [`NAMES`], as [`Settings::set`] takes it.
  pub fn get(mut self, name: &str) -> Option<String> {
    if name == OFF_BELOW && self.floor_on {
      return Some(self.floor.to_string());
    }

    self.flag(name).map(|on| if *on { "on".into() } else { "off".into() })
  }

  pub fn set(&mut self, name: &str, value: &str) -> Result<(), String> {
    if name == OFF_BELOW && value != "off" {
      let floor = value.parse().ok().filter(is_floor);
      self.floor = floor.ok_or("off-below takes 10 to 90 by tens, or off")?;
      self.floor_on = true;
      return Ok(());
    }

    let flag = self.flag(name).ok_or_else(|| format!("unknown setting {name}: see awake help"))?;
    *flag = on(name, value)?;
    Ok(())
  }

  fn flag(&mut self, name: &str) -> Option<&mut bool> {
    Some(match name {
      "awake-at-launch" => &mut self.on_launch,
      "display-sleep" => &mut self.display_sleeps,
      "lid-display" => &mut self.lid_display,
      "off-on-lock" => &mut self.off_on_lock,
      "show-time-left" => &mut self.show_left,
      OFF_BELOW => &mut self.floor_on,
      "off-in-low-power" => &mut self.off_in_low_power,
      "off-unplugged" => &mut self.off_unplugged,
      _ => return None,
    })
  }
}

/// A level the slider can stand at.
fn is_floor(floor: &u32) -> bool {
  (FLOOR_MIN..=FLOOR_MAX).contains(floor) && floor.is_multiple_of(FLOOR_STEP)
}

/// The value of the on/off setting `name`.
pub fn on(name: &str, value: &str) -> Result<bool, String> {
  match value {
    "on" => Ok(true),
    "off" => Ok(false),
    _ => Err(format!("{name} takes on or off")),
  }
}

#[cfg(test)]
mod tests {
  use super::*;

  #[test]
  fn every_setting_reads_back_as_set() {
    for (name, ..) in NAMES.into_iter().filter(|(name, ..)| *name != LOGIN) {
      let mut s = Settings::default();
      assert_eq!(s.get(name).as_deref(), Some("off"), "{name}");

      let value = if name == OFF_BELOW { "30" } else { "on" };
      s.set(name, value).unwrap();
      assert_ne!(s, Settings::default(), "{name}");
      assert_eq!(s.get(name).as_deref(), Some(value), "{name}");

      s.set(name, "off").unwrap();
      assert_eq!(s.get(name).as_deref(), Some("off"), "{name}");
    }
  }

  #[test]
  fn the_display_sleeps_as_the_lid_says() {
    let lids = [Some(true), Some(false), None];
    let on = |display_sleeps, lid_display| {
      let s = Settings { display_sleeps, lid_display, ..Settings::default() };
      lids.map(|lid| s.display_on(lid))
    };
    assert_eq!(on(false, false), [true, true, true]);
    assert_eq!(on(false, true), [true, true, true]);
    assert_eq!(on(true, false), [false, false, false]);
    assert_eq!(on(true, true), [true, false, false]);
  }

  #[test]
  fn a_bad_value_changes_nothing() {
    let mut s = Settings::default();
    let bad = [("off-below", "35"), ("off-below", "on"), ("display-sleep", "yes"), ("nap", "on")];
    for (name, value) in bad {
      assert!(s.set(name, value).is_err(), "{name} {value}");
      assert_eq!(s, Settings::default(), "{name} {value}");
    }
  }
}
