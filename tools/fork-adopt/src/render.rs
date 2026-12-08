// SPDX-License-Identifier: AGPL-3.0-or-later
//! The files the tool writes: the fork's CI, Nix and Dependabot from
//! `templates/`, its NOTICE, its `AGENTS.md` section and the pull request bodies.

use crate::fork::{Fork, ORG};
use crate::licence::Ours;

/// A template and where it goes in the fork. `{{GRADLE}}/` marks the Gradle folder.
const TEMPLATES: &[(&str, &str)] = &[
    (
        ".github/workflows/ankiquest-ci.yml",
        include_str!("../templates/ankiquest-ci.yml"),
    ),
    (
        ".github/workflows/ankiquest-zizmor.yml",
        include_str!("../templates/ankiquest-zizmor.yml"),
    ),
    (
        ".github/workflows/nightly.yml",
        include_str!("../templates/nightly.yml"),
    ),
    (
        ".github/zizmor.yml",
        include_str!("../templates/zizmor.yml"),
    ),
    (
        ".github/dependabot.yml",
        include_str!("../templates/dependabot.yml"),
    ),
    ("flake.nix", include_str!("../templates/flake.nix")),
    ("flake.lock", include_str!("../templates/flake.lock")),
];

const ASSISTED_BY: &str = "Assisted-by: Claude Opus 5.5";

/// Fills the `{{KEY}}` placeholders. Only these keys: the templates also
/// hold GitHub's `${{ ... }}` expressions, which stay as they are.
fn fill(template: &str, fork: &Fork) -> String {
    let rooted = if fork.gradle_dir == "." {
        ""
    } else {
        fork.gradle_dir.as_str()
    };
    template
        .replace("{{SPDX}}", fork.ours.spdx())
        .replace("{{GRADLE_DIR_ROOTED}}", rooted)
        .replace("{{GRADLE_DIR}}", &fork.gradle_dir)
        .replace("{{APP}}", &fork.app)
        .replace("{{REPO}}", &fork.repo)
}

/// Every file the fork's `ankiquest-ci` branch adds, as (path, contents).
pub fn files(fork: &Fork) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = TEMPLATES
        .iter()
        .map(|(path, template)| (path.to_string(), fill(template, fork)))
        .collect();
    let paths: Vec<&str> = TEMPLATES.iter().map(|(path, _)| *path).collect();
    out.push(("NOTICE".into(), notice(fork, &paths)));
    out
}

fn notice(fork: &Fork, paths: &[&str]) -> String {
    let licence = match fork.ours {
        Ours::Agpl => "AnkiQuest's additions are licensed under the GNU Affero General Public\n\
License, version 3 or (at your option) any later version\n\
(AGPL-3.0-or-later): https://www.gnu.org/licenses/agpl-3.0.html.\n\
\n\
The combined app is therefore distributed under AGPL-3.0-or-later; the\n\
upstream notices in LICENSE stay with upstream's files."
            .to_string(),
        Ours::Gpl2 => "Upstream is GPL-2.0 with no \"or later\" statement, so AGPL code can't be\n\
combined with it. AnkiQuest's additions are licensed under the GNU General\n\
Public License, version 2 or (at your option) any later version\n\
(GPL-2.0-or-later): https://www.gnu.org/licenses/old-licenses/gpl-2.0.html."
            .to_string(),
    };
    let list: String = paths.iter().map(|path| format!("- {path}\n")).collect();
    format!(
        "AnkiQuest changes\n=================\n\n\
This repository is AnkiQuest's fork of {up}, licensed\n\
under {spdx} (see LICENSE). Upstream's code keeps that licence\n\
and its notices.\n\n\
{licence}\n\n\
Files added by AnkiQuest (source files carry\n\
`SPDX-License-Identifier: {ours}`):\n\n{list}",
        up = fork.upstream,
        spdx = fork.upstream_spdx,
        ours = fork.ours.spdx(),
    )
}

/// The fork's section in `agents/repos/<repo>.md`.
pub fn agents_section(fork: &Fork, languages: &str) -> String {
    let licence = match fork.ours {
        Ours::Agpl => String::new(),
        Ours::Gpl2 => "- **Licence.** Upstream is GPL-2.0 with no \"or later\" statement, so AGPL code can't be combined with it. Our files here are GPL-2.0-or-later, not AGPL; `NOTICE` lists them.\n".into(),
    };
    format!(
        "## This repository\n\n\
{full} is a fork of [{up}](https://github.com/{up}). {purpose}\n\n\
- **Branches.** `master` is our version: upstream plus our CI, Nix shell and Dependabot, AnkiQuest support (the `org.ankiquest` app id and the choice between AnkiDroid and AnkiQuest), and, once published, `org.ankiquest:api`. `ankidroid-provider-check` and `ankiquest-support` are proposals for upstream: keep them in upstream's style, without AnkiQuest-only changes; merge upstream into them when it moves.\n\
- **Upstream merges** come from the sync job's pull request; merge with a merge commit.\n\
- **Languages.** {languages}, as upstream.\n\
{licence}\
- **Releases** are upstream's; don't publish from this fork. The nightly debug APK on `master` is for testing.\n\
- **Checks to run** before pushing: `./gradlew testDebugUnitTest lintDebug`{dir}, and `nix flake check` for Nix changes.\n",
        full = fork.full(),
        up = fork.upstream,
        purpose = fork.purpose,
        dir = if fork.gradle_dir == "." {
            String::new()
        } else {
            format!(" in `{}/`", fork.gradle_dir)
        },
    )
}

/// The commit message for the fork's `ankiquest-ci` branch.
pub fn fork_commit(fork: &Fork) -> String {
    format!(
        "ci: add AnkiQuest CI, Nix, Dependabot and nightly builds\n\n\
Use the shared workflows and dev shell from {ORG}/Infra, as the other\n\
third-party forks do. Nightly debug APKs are published as\n\
AnkiQuest-{app} on every push to master. NOTICE lists our files and\n\
their licence ({ours}).\n\n{ASSISTED_BY}\n",
        app = fork.app,
        ours = fork.ours.spdx(),
    )
}

pub fn fork_pr(fork: &Fork) -> String {
    let files: String = files(fork)
        .iter()
        .map(|(path, _)| format!("| `{path}` | AnkiQuest/Infra template |\n"))
        .collect();
    format!(
        "> [!NOTE]\n> {ASSISTED_BY}\n\n\
Claude Code, writing for hill:\n\n\
Adds the CI, Nix shell, Dependabot and nightly builds every third-party fork has.\n\n\
| File | Source |\n|---|---|\n{files}\n\
Before the first nightly run:\n\n\
- The `NIGHTLY_DEBUG_KEYSTORE` organization secret needs access to {full}.\n\
- `FORK_SYNC_TOKEN` needs access to {full} for the sync job.\n\
- The app's Gradle build must accept `-PabiSplits=true` (see AnkiQuest/Infra `tools/fork-adopt`).\n\n\
Tests: not run here; CI runs them.\n",
        full = fork.full(),
    )
}

pub fn register_commit(fork: &Fork) -> String {
    format!(
        "feat(agents): add {full}\n\n\
Register the third-party fork of {up}.\n\n\
The sync job merges upstream's {branch}. The agents job writes its\n\
AGENTS.md. shared.md lists it.\n\n{ASSISTED_BY}\n",
        full = fork.full(),
        up = fork.upstream,
        branch = fork.upstream_branch,
    )
}

pub fn register_pr(fork: &Fork) -> String {
    format!(
        "> [!NOTE]\n> {ASSISTED_BY}\n\n\
Claude Code, writing for hill:\n\n\
Registers {full}, a fork of {up}.\n\n\
| File | Change |\n|---|---|\n\
| `sync/forks.json`, `sync/README.md` | The sync job merges upstream `{branch}`. |\n\
| `.github/workflows/agents.yml` | The agents job writes its `AGENTS.md`. |\n\
| `agents/shared.md` | Repository table, fork diagram, third-party list. |\n\
| `agents/repos/{repo}.md` | Its \"This repository\" section. |\n\n\
`FORK_SYNC_TOKEN` needs access to {full} before the jobs run.\n",
        full = fork.full(),
        up = fork.upstream,
        branch = fork.upstream_branch,
        repo = fork.repo,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fork(ours: Ours, gradle_dir: &str) -> Fork {
        Fork {
            upstream: "someone/Cards".into(),
            upstream_branch: "main".into(),
            upstream_spdx: "MIT".into(),
            repo: "Cards".into(),
            app: "Cards".into(),
            gradle_dir: gradle_dir.into(),
            purpose: "Cards on a watch.".into(),
            ours,
        }
    }

    #[test]
    fn fills_only_our_placeholders() {
        for (path, text) in files(&fork(Ours::Agpl, "android")) {
            let ours = text.replace("${{", "");
            assert!(!ours.contains("{{"), "{path} keeps a placeholder");
        }
        let nightly = files(&fork(Ours::Agpl, "android"))
            .into_iter()
            .find(|(p, _)| p.ends_with("nightly.yml"))
            .unwrap()
            .1;
        assert!(nightly.contains("${{"), "GitHub expressions stay");
        assert!(nightly.contains("AnkiQuest-Cards"));
    }

    #[test]
    fn dependabot_directory() {
        let at = |dir| {
            files(&fork(Ours::Agpl, dir))
                .into_iter()
                .find(|(p, _)| p.ends_with("dependabot.yml"))
                .unwrap()
                .1
        };
        assert!(at("android").contains("directory: /android\n"));
        assert!(at(".").contains("directory: /\n"));
    }

    #[test]
    fn gpl2_licence() {
        let all = files(&fork(Ours::Gpl2, "."));
        assert!(
            all.iter()
                .all(|(_, text)| !text.contains("AGPL-3.0-or-later")
                    || text.starts_with("AnkiQuest changes"))
        );
        let section = agents_section(&fork(Ours::Gpl2, "."), "Java");
        assert!(section.contains("**Licence.**"));
        assert!(section.starts_with("## This repository\n"));
        assert_eq!(section.matches("\n## ").count(), 0);
    }
}
