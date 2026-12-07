// SPDX-License-Identifier: AGPL-3.0-or-later
//! Which licence our files in a fork carry, from upstream's.

/// The licence of the files AnkiQuest adds to a fork.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ours {
    /// Upstream's licence allows combining with the AGPL.
    Agpl,
    /// GPL-2.0 without "or later" can't be combined with the AGPL.
    Gpl2,
}

impl Ours {
    pub fn spdx(self) -> &'static str {
        match self {
            Self::Agpl => "AGPL-3.0-or-later",
            Self::Gpl2 => "GPL-2.0-or-later",
        }
    }
}

/// Upstream licences whose code our AGPL files may combine with.
const AGPL_COMPATIBLE: &[&str] = &[
    "MIT",
    "BSD-2-Clause",
    "BSD-3-Clause",
    "ISC",
    "Apache-2.0",
    "Unlicense",
    "GPL-3.0",
    "GPL-3.0-only",
    "GPL-3.0-or-later",
    "AGPL-3.0",
    "AGPL-3.0-only",
    "AGPL-3.0-or-later",
];

/// Our licence for an upstream under `spdx`, or None when a person must
/// decide (no licence, an unknown one, or GPL-2.0 that may be "or later").
pub fn ours(spdx: &str) -> Option<Ours> {
    if AGPL_COMPATIBLE.contains(&spdx) {
        return Some(Ours::Agpl);
    }
    if spdx == "GPL-2.0-only" {
        return Some(Ours::Gpl2);
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn licences() {
        assert_eq!(ours("MIT"), Some(Ours::Agpl));
        assert_eq!(ours("GPL-3.0"), Some(Ours::Agpl));
        assert_eq!(ours("GPL-2.0-only"), Some(Ours::Gpl2));
        assert_eq!(ours("GPL-2.0"), None);
        assert_eq!(ours("NOASSERTION"), None);
    }
}
