# bluebabel-ui

A component library for GPUI applications. It follows the shape and motion of the Material 3 Expressive guidelines and uses a monochrome scheme of neutral colour roles. Behaviour such as focus, keyboard operation and accessibility roles comes from [gpui-base](https://github.com/longbridge/gpui-kit); this library owns appearance.

## Crates

| Crate | Role |
|---|---|
| `bluebabel-ui-tokens` | Design tokens for colour roles, shape, typography and motion. Plain data with no GPUI dependency. |
| `bluebabel-ui` | Exposes the tokens to GPUI as a global theme and holds the components built on it. |
| `bluebabel-ui-gallery` | An executable that shows the components in one window. |

The tokens define colour roles for light and dark appearance, a corner radius scale of 12, 20, 28 and 36 px, and the Material 3 Expressive spring values. Springs for position and size may overshoot their target and return; springs for colour and opacity never pass it.

## Running

```bash
cargo run
```

The gallery window opens in the system's light or dark appearance. Text is set in [Pretendard](https://github.com/orioncactus/pretendard), which must be installed on the system.

Run the tests with:

```bash
cargo test --workspace
```

## GPUI version

GPUI is distributed as `gpui-pre`, a crate of snapshots of the Zed repository, and each `gpui-kit` release is pinned to exactly one snapshot. The API may differ between snapshots, so the workspace `Cargo.toml` names both crates with exact versions that belong together. Change the two entries together when moving to a newer version.

## License

Distributed under the [Apache License 2.0](LICENSE). Material Design is a trademark of Google LLC; this project is not affiliated with Google.
