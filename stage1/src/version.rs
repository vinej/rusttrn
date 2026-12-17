//! Exercise 1.3: a SemVer `x.y.z` version as a real type.
//!
//! rica handles versions as strings: `foundation/src/branches/version.rs` splits `"1.2.3"` on `.` inside
//! `next_version` every time it needs the numbers. Here you build the type it could use instead.
//!
//! Your job, in this order (each step has its tests):
//!
//! 1. `FromStr` for `Version`: `"1.2.3".parse::<Version>()`. Exactly three parts, each a `u32`. Errors are given
//!    (`ParseVersionError`).
//! 2. `Display` for `Version`: prints `1.2.3`, so `v.to_string()` and `format!("{v}")` work.
//! 3. `PartialOrd` for `Version`: `1.10.0 > 1.9.0`, which string comparison gets wrong. Write it by hand first, then
//!    ask yourself whether `#[derive(PartialOrd, Ord)]` would give the same answer, and why field order matters.
//! 4. Stretch (ignored tests, run with `cargo test -p stage1 version -- --include-ignored`): `bumped`, rica's rule
//!    of CORE-30 on this type.
//!
//! Then compare with rica's `next_version` and note in `stage1/README.md` what the type buys.
//!
//! Run: `cargo test -p stage1 version`

use std::cmp::Ordering;
use std::fmt;
use std::str::FromStr;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Version {
    pub major: u32,
    pub minor: u32,
    pub patch: u32,
}

/// Why a text is not a version. Given: you only build and return these.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ParseVersionError {
    /// `"1.2"` has 2 parts, `"1.2.3.4"` has 4.
    WrongPartCount(usize),
    /// The part that is not a `u32`: `"x"` in `"1.x.3"`.
    NotANumber(String),
}

impl fmt::Display for ParseVersionError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ParseVersionError::WrongPartCount(n) => write!(f, "a version has 3 parts, not {n}"),
            ParseVersionError::NotANumber(part) => write!(f, "{part:?} is not a number"),
        }
    }
}

impl std::error::Error for ParseVersionError {}

impl Version {
    pub fn new(major: u32, minor: u32, patch: u32) -> Version {
        Version { major, minor, patch }
    }
}

impl FromStr for Version {
    type Err = ParseVersionError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let _ = s;
        todo!("exercise 1.3, step 1: split on '.', check the count, parse each part with `?`")
    }
}

impl fmt::Display for Version {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let _ = f;
        todo!("exercise 1.3, step 2: write!(f, ...)")
    }
}

impl PartialOrd for Version {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        let _ = other;
        todo!("exercise 1.3, step 3: compare major, then minor, then patch (look at Ordering::then_with)")
    }
}

/// What a commit asks for, as in rica's `foundation::branches::version::Bump`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Bump {
    Patch,
    Minor,
    Major,
}

impl Version {
    /// Stretch: the next version. `Patch` raises z; `Minor` raises y and resets z; `Major` raises x and resets y and
    /// z, except while x is 0 (SemVer's initial development), where a breaking change only raises y. Same rule as
    /// rica's `next_version`: use one `match` on `(bump, self.major)`.
    pub fn bumped(self, bump: Bump) -> Version {
        let _ = bump;
        todo!("exercise 1.3, stretch: rica's bump rule")
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Step 1: FromStr

    #[test]
    fn parses_three_numbers() {
        assert_eq!("1.2.3".parse::<Version>(), Ok(Version::new(1, 2, 3)));
        assert_eq!("0.0.0".parse::<Version>(), Ok(Version::new(0, 0, 0)));
    }

    #[test]
    fn refuses_the_wrong_number_of_parts() {
        assert_eq!("1.2".parse::<Version>(), Err(ParseVersionError::WrongPartCount(2)));
        assert_eq!("1.2.3.4".parse::<Version>(), Err(ParseVersionError::WrongPartCount(4)));
        assert_eq!("".parse::<Version>(), Err(ParseVersionError::WrongPartCount(1)));
    }

    #[test]
    fn refuses_a_part_that_is_not_a_number() {
        assert_eq!("1.x.3".parse::<Version>(), Err(ParseVersionError::NotANumber("x".into())));
        assert_eq!("1.2.-3".parse::<Version>(), Err(ParseVersionError::NotANumber("-3".into())));
        assert_eq!("v1.2.3".parse::<Version>(), Err(ParseVersionError::NotANumber("v1".into())));
    }

    // Step 2: Display

    #[test]
    fn displays_as_x_y_z() {
        assert_eq!(Version::new(1, 10, 0).to_string(), "1.10.0");
    }

    #[test]
    fn parse_and_display_round_trip() {
        for text in ["0.1.0", "1.2.3", "10.20.30"] {
            assert_eq!(text.parse::<Version>().unwrap().to_string(), text);
        }
    }

    // Step 3: PartialOrd

    #[test]
    fn compares_numbers_not_text() {
        assert!(Version::new(1, 10, 0) > Version::new(1, 9, 0));
        assert!("1.10.0" < "1.9.0", "this is why strings are the wrong type");
    }

    #[test]
    fn major_wins_over_minor_and_patch() {
        assert!(Version::new(2, 0, 0) > Version::new(1, 99, 99));
        assert!(Version::new(1, 2, 3) < Version::new(1, 2, 4));
        assert_eq!(Version::new(1, 2, 3).partial_cmp(&Version::new(1, 2, 3)), Some(Ordering::Equal));
    }

    #[test]
    fn sorts_a_list_of_versions() {
        let mut list: Vec<Version> = ["1.10.0", "0.9.9", "1.2.3", "1.9.0"].iter().map(|s| s.parse().unwrap()).collect();
        list.sort_by(|a, b| a.partial_cmp(b).unwrap());
        let sorted: Vec<String> = list.iter().map(Version::to_string).collect();
        assert_eq!(sorted, ["0.9.9", "1.2.3", "1.9.0", "1.10.0"]);
    }

    // Stretch: bumped

    #[test]
    #[ignore = "stretch"]
    fn bump_patch_and_minor() {
        assert_eq!(Version::new(1, 2, 3).bumped(Bump::Patch), Version::new(1, 2, 4));
        assert_eq!(Version::new(1, 2, 3).bumped(Bump::Minor), Version::new(1, 3, 0));
    }

    #[test]
    #[ignore = "stretch"]
    fn bump_major() {
        assert_eq!(Version::new(1, 2, 3).bumped(Bump::Major), Version::new(2, 0, 0));
        assert_eq!(Version::new(0, 4, 1).bumped(Bump::Major), Version::new(0, 5, 0), "0.y.z: breaking raises y");
    }
}
