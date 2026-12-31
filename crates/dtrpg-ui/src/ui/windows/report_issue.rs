//! What Libri hands Postillion's "Report Issue" window: the repository, the
//! build diagnostics, the application log, scrub rules for
//! DriveThruRPG credentials, and this app's text. Postillion owns the window
//! and files through `gh`, falling back to the browser.

use std::path::{Path, PathBuf};

use dtrpg_core::constants::{
    GH_FALLBACK_DIRS, REPORT_BUG_PREFIX, REPORT_FEATURE_PREFIX, REPORT_LOG_NAME, REPORT_REPO,
};
use dtrpg_core::logging::platform_log_dir;
use dtrpg_core::platform::{Platform, PlatformIntegration as _};
use gpui::App;
use postillion::ui::{Diagnostic, Kind, ReportContext};
use postillion::{Config, LogSource, ScrubRule};
use rust_i18n::t;

use crate::build_info;

/// What Postillion's built-in scrub doesn't know: the SDK's `applicationKey`
/// parameter, bare JWTs, and response bodies it logged as `payload=`. Rules
/// work one line at a time; `dtrpg_core::logging` drops multiline bodies before
/// they reach the file.
const SCRUB_RULES: [(&str, &str); 3] = [(r"payload=.*", "payload=<redacted>"),
                                        (r#"(?i)(?P<name>application_?key)(?P<sep>"?\s*[:=]\s*"?)[^\s"',;}&)]+"#,
                                         "${name}${sep}<redacted>"),
                                        (r"\beyJ[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+\.[A-Za-z0-9_-]+",
                                         "<token>")];

/// Opens the report window, or raises the one already open.
pub fn open_report_issue(cx: &mut App) {
    match context() {
        Ok(context) => postillion::ui::open(cx, context, None),
        Err(error) => tracing::error!(%error, "could not build the report window"),
    }
}

/// Postillion's settings. Only a mistake in the constants above can make this
/// fail, which the tests catch.
fn config() -> Result<Config, String> {
    let mut config = Config::new(REPORT_REPO).map_err(|error| format!("{error:?}"))?;
    for (pattern, replacement) in SCRUB_RULES {
        let rule = ScrubRule::new(pattern, replacement).map_err(|error| error.to_string())?;
        config.scrub_rules.push(rule);
    }
    Ok(config)
}

/// No labels: a `labels=` compose URL is a 404 for people who may not label.
/// The kinds tell reports apart by title instead.
fn context() -> Result<ReportContext, String> {
    Ok(ReportContext { config: config()?,
                       diagnostics: diagnostics(),
                       label: None,
                       kinds: vec![kind(t!("report.kind_bug").into_owned(), REPORT_BUG_PREFIX),
                                   kind(t!("report.kind_feature").into_owned(),
                                        REPORT_FEATURE_PREFIX),],
                       logs: vec![LogSource { name:      t!("report.log_name").into_owned(),
                                              copy_name: REPORT_LOG_NAME.to_owned(),
                                              path:      newest_log(&platform_log_dir()), }],
                       gh_path,
                       lookup: Some(lookup),
                       reveal: Some(|path| Platform.reveal(path).is_ok()),
                       open_url: Some(|url| open::that(url).is_ok()) })
}

fn kind(name: String, title_prefix: &str) -> Kind {
    Kind { name,
           title_prefix: Some(title_prefix.to_owned()),
           ..Kind::default() }
}

/// The names stay English: they head lines in the issue body, which whoever
/// triages it reads.
fn diagnostics() -> Vec<Diagnostic> {
    [("Version", env!("CARGO_PKG_VERSION")),
     ("Commit", build_info::GIT_HASH),
     ("Build Date", build_info::BUILD_DATE),
     ("Target", build_info::TARGET)].map(|(label, value)| Diagnostic { label: label.to_owned(),
                                                                       value: value.to_owned(), })
                                    .into()
}

/// The newest rolling log file, or `None` when there is none.
fn newest_log(dir: &Path) -> Option<PathBuf> {
    std::fs::read_dir(dir).ok()?
                          .filter_map(Result::ok)
                          .filter(|entry| {
                              entry.file_name()
                                   .to_string_lossy()
                                   .starts_with(REPORT_LOG_NAME)
                          })
                          .max_by_key(|entry| {
                              entry.metadata().and_then(|meta| meta.modified()).ok()
                          })
                          .map(|entry| entry.path())
}

/// `PATH` plus the Homebrew directories a Finder-launched app's `PATH` lacks.
fn gh_path() -> String {
    let path = std::env::var_os("PATH").unwrap_or_default();
    let dirs = std::env::split_paths(&path).chain(GH_FALLBACK_DIRS.iter().map(PathBuf::from));
    std::env::join_paths(dirs).map_or_else(|_| path.to_string_lossy().into_owned(),
                                           |joined| joined.to_string_lossy().into_owned())
}

/// This app's text for one of Postillion's keys; `None` keeps its English.
/// The language files write `%{name}`, Postillion fills `{name}`.
fn lookup(key: &str) -> Option<String> {
    let text = t!(key);
    (!text.ends_with(key)).then(|| text.replace("%{", "{"))
}

#[cfg(test)]
mod tests;
