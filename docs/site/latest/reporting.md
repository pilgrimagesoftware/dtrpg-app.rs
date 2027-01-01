---
title: Reporting a problem
version: latest
slug: reporting
---

# Reporting a problem

Choose **Help > Report a Feature/Bug…** and fill in the subject and description.
Choose **Bug** or **Feature Request**; the issue title starts with `[Bug]` or
`[Feature Request]`. Reports are public GitHub issues.

If the [GitHub CLI](https://cli.github.com) (`gh`) is installed and signed in,
**Report** files the issue for you. Otherwise, or if `gh` fails, it opens a
prefilled issue in your browser. After a `gh` failure, check that the issue was
not already filed before submitting it again.

## Attachments

The application log is not attached unless you check it. Libri removes tokens,
API keys, email addresses and your home directory from it first. It can still
name files and titles from your library.

GitHub has no upload for attachments, so drag screenshots onto the issue page
yourself. When the report opens in the browser, do the same with the log copy
Libri shows you.
