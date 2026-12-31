use postillion::scrub::scrub_with;
use postillion::ui::keys;

use super::*;

#[test]
fn drivethrurpg_credentials_and_the_home_directory_are_scrubbed() {
    let rules = config().map(|config| config.scrub_rules)
                        .unwrap_or_default();
    assert_eq!(rules.len(), SCRUB_RULES.len());
    let marker = "v4lueToRemove123";
    let blob = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.sig_part-1";
    let lines = [format!("POST /api/vBeta/auth_key?applicationKey={marker}"),
                 format!("application_key: \"{marker}\""),
                 format!("refreshToken={marker}"),
                 format!("access_token: \"{marker}\""),
                 format!("api_key={marker}"),
                 format!("Authorization: {marker}"),
                 format!("got {blob} back"),
                 "opened /Users/someone/Library/book.pdf".to_owned()];

    let scrubbed = scrub_with(&lines.join("\n"), Some("/Users/someone"), &rules);

    assert!(!scrubbed.contains(secret), "{scrubbed}");
    assert!(!scrubbed.contains(jwt), "{scrubbed}");
    assert!(!scrubbed.contains("/Users/someone"), "{scrubbed}");
}

#[test]
fn every_window_string_resolves() {
    let all = [keys::TITLE,
               keys::KIND_LABEL,
               keys::DIAGNOSTICS_LABEL,
               keys::DIAGNOSTICS_HINT,
               keys::LOGS_LABEL,
               keys::SCREENSHOTS_LABEL,
               keys::SUBJECT_LABEL,
               keys::SUBJECT_PLACEHOLDER,
               keys::DESCRIPTION_LABEL,
               keys::DESCRIPTION_PLACEHOLDER,
               keys::CANCEL,
               keys::DISCARD_TITLE,
               keys::DISCARD_DETAIL,
               keys::DISCARD_KEEP,
               keys::DISCARD_CONFIRM,
               keys::REPORT,
               keys::REPORTING,
               keys::ROUTE_CHECKING,
               keys::ROUTE_GH,
               keys::ROUTE_BROWSER,
               keys::ROUTE_UNAVAILABLE,
               keys::FILED,
               keys::FILED_TITLE,
               keys::FALLBACK,
               keys::SCREENSHOTS_HEADING,
               keys::SCREENSHOTS_BODY_NOTE,
               keys::SCREENSHOTS_ADD,
               keys::SCREENSHOTS_REMOVE,
               keys::SCREENSHOTS_SKIPPED,
               keys::FILED_SCREENSHOTS,
               keys::FILED_SCREENSHOTS_BY_HAND,
               keys::LOGS_HEADING,
               keys::LOGS_BY_HAND,
               keys::LOGS_UNREADABLE,
               keys::BROWSER_FILES_BY_HAND,
               keys::TRUNCATED,
               keys::FAILED,
               keys::PUBLIC_NOTE,
               keys::FAILED_AND_OPEN_FAILED,
               keys::ROUTE_BROWSER_LOGS,
               keys::LOGS_HINT,
               keys::SCREENSHOTS_HINT,
               keys::OPEN_FAILED,
               keys::COPIED];
    let missing: Vec<&str> = all.into_iter()
                                .filter(|key| lookup(key).is_none())
                                .collect();
    assert_eq!(missing, Vec::<&str>::new());
    assert_eq!(lookup("report_issue.no_such_key"), None);
    assert_eq!(lookup(keys::FILED).as_deref(), Some("Filed {issue}"));
}

#[test]
fn kinds_file_under_repository_labels() {
    let labels: Vec<Option<String>> = context().map(|context| context.kinds)
                                               .unwrap_or_default()
                                               .into_iter()
                                               .map(|kind| kind.label)
                                               .collect();
    assert_eq!(labels,
               [Some("bug".to_owned()), Some("enhancement".to_owned())]);
}

#[test]
fn newest_log_ignores_other_files() {
    let Ok(dir) = tempfile::tempdir()
    else {
        unreachable!("temp dir");
    };
    assert_eq!(newest_log(dir.path()), None);
    assert!(std::fs::write(dir.path().join("other.txt"), "x").is_ok());
    assert!(std::fs::write(dir.path().join("libri.log.2026-12-30"), "x").is_ok());

    assert_eq!(newest_log(dir.path()),
               Some(dir.path().join("libri.log.2026-12-30")));
}
