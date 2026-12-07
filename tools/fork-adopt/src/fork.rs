// SPDX-License-Identifier: AGPL-3.0-or-later
//! What the tool knows about the fork it adopts.

use crate::licence::Ours;

pub const ORG: &str = "AnkiQuest";

pub struct Fork {
    /// Upstream's `owner/name`.
    pub upstream: String,
    /// Upstream's default branch.
    pub upstream_branch: String,
    /// Upstream's licence, as GitHub reports it.
    pub upstream_spdx: String,
    /// The fork's name in the organization: upstream's name.
    pub repo: String,
    /// The app's name in the APK name `AnkiQuest-<app>`.
    pub app: String,
    /// The folder with `gradlew`, relative to the repository root; `.` for the root.
    pub gradle_dir: String,
    /// One sentence on what the app does, for the repository table.
    pub purpose: String,
    pub ours: Ours,
}

impl Fork {
    pub fn full(&self) -> String {
        format!("{ORG}/{}", self.repo)
    }
}
