# Pin gpui-kit 0.12.0

## Status

Superseded by [ADR 0013](0013-gpui-kit-1-2-and-postillion.md)

## Context

ADR 0001 moved the app to `gpui-kit` and its `gpui-pre` family, which must be pinned together so that our `Context`, `Window` and `App` types are the ones gpui-kit's widgets use. The pin was 0.8.0 with `gpui-pre` 0.3.9. Postillion, which the app is due to adopt (issue #577), requires `gpui-kit =0.12.0`, and two `gpui` versions cannot share one build.

## Decision

Pin `gpui-kit = "=0.12.0"`, `gpui-pre = "=0.3.15"` and `gpui-pre-platform = "=0.3.15"`.

`gpui-kit` 0.12.0 also offers a `gpui-fast` backend. The app keeps the default `gpui-pre` backend.

## Consequences

- Postillion 0.3.1 can be added without a second `gpui`.
- `gpui-pre-macros` 0.3.15 needs Rust 1.100, so `rust-toolchain.toml` moves from 1.99.0 to 1.100.1 and the MSRV to 1.100.
- The gpui-kit pin is exact, so later releases, including 1.x, need a deliberate bump that moves `gpui-pre` with it.
- `Cargo.lock` lists the `gpui-fast` crates as optional dependencies, though they are not built.
