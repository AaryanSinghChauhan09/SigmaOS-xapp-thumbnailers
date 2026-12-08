# SigmaOS-xapp-thumbnailers

Thumbnailers for XApp file managers

- **Category:** Developer Tools
- **Engine:** xapp_lib
- **Language:** Rust

## Build & Test

```sh
cargo build
cargo test
```

Part of the SigmaOS multi-repository component ecosystem.

## Commands

`sigmaos-xapp-thumbnailers` — MIME-type thumbnailer registry.

- `add/remove/list/lookup/render/run`
- `path` — print state file location

State persists as JSON under `$XDG_STATE_HOME/sigmaos/`.

## See Also

- [SigmaOS-system](https://github.com/AaryanSinghChauhan09/SigmaOS-system) — Base system orchestration, process supervision, and resource management
