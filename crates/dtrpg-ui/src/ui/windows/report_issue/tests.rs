use postillion::body::compose_url;
use postillion::logs::read_all;
use postillion::ui::keys;

use super::*;

#[test]
fn an_attached_log_loses_credentials_emails_payloads_and_the_home_directory() {
    let rules = config().map(|config| config.scrub_rules)
                        .unwrap_or_default();
    assert_eq!(rules.len(), SCRUB_RULES.len());
    let marker = "v4lueToRemove123";
    let blob = "eyJhbGciOiJIUzI1NiJ9.eyJzdWIiOiIxIn0.sig_part-1";
    let mailbox = "reader@example.com";
    let lines = [format!("POST /api/vBeta/auth_key?applicationKey={marker}"),
                 format!("application_key: \"{marker}\""),
                 format!("refreshToken={marker}"),
                 format!("access_token: \"{marker}\""),
                 format!("api_key={marker}"),
                 format!("Authorization: {marker}"),
                 format!("got {blob} back"),
                 format!("signing in {mailbox}"),
                 format!("decode failed payload={{\"name\":\"{marker}\"}}"),
                 "opened /Users/someone/Library/book.pdf".to_owned()];
    let Ok(dir) = tempfile::tempdir()
    else {
        unreachable!("temp dir");
    };
    let path = dir.path().join(REPORT_LOG_NAME);
    assert!(std::fs::write(&path, lines.join("\n")).is_ok());
    let source = LogSource { name:      "log".to_owned(),
                             copy_name: REPORT_LOG_NAME.to_owned(),
                             path:      Some(path), };

    let scrubbed: String =
        read_all(&[source], Some("/Users/someone"), &rules).into_iter()
                                                           .filter_map(|log| log.text)
                                                           .collect();

    assert!(scrubbed.contains("book.pdf"), "{scrubbed}");
    for removed in [marker, blob, mailbox, "/Users/someone"] {
        assert!(!scrubbed.contains(removed), "{removed} in {scrubbed}");
    }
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
fn the_chooser_offers_bug_and_feature_and_neither_asks_for_a_label() {
    let Ok(context) = context()
    else {
        unreachable!("the constants build a context");
    };
    assert_eq!(context.kinds.len(), 2);
    for (index, title) in ["[Bug] s", "[Feature Request] s"].into_iter().enumerate() {
        let report = context.report("s".to_owned(), "d".to_owned(), index);
        let url = compose_url(REPORT_REPO, &report);
        assert_eq!(report.title, title);
        assert!(!url.contains("labels="), "{url}");
    }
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
