# NeoOS

**An independent, Android-hosted compatibility platform built with a polyglot systems architecture.**

NeoOS is an experimental project exploring a modular runtime and application environment hosted by Android. It is **not iOS**, does not contain Apple's proprietary operating system, and does not claim to run unmodified iOS applications. Swift and Objective-C work is focused on independently implemented language/runtime compatibility and APIs.

## Project principles

- Android-hosted first; no root required for the normal host application.
- ARM64 first, with other Android ABIs evaluated separately.
- Modular components with explicit interfaces.
- Memory-safe Rust for core orchestration, C/C++ for native engine components, and Java for Android framework integration.
- Independent, documented compatibility APIs.
- No proprietary Apple binaries, frameworks, assets, or copied implementation code.

## Language responsibilities

| Language | Planned responsibility |
|---|---|
| C++ | Native engine, graphics abstractions, compositor |
| Java | Android host app, lifecycle, permissions, platform services |
| C | Narrow low-level interfaces and portable native utilities |
| Swift | Independently implemented Swift-facing compatibility layer |
| Go | Developer tools and selected background services |
| Objective-C | Independently implemented Objective-C runtime/API compatibility |
| Rust | Core orchestration, state management, safe subsystem interfaces |
| Python | Build helpers, validation and test automation |

These are architectural roles, not language-percentage targets.

## Repository layout

```text
NeoOS/
├── android/              # Android host application (Java)
├── crates/
│   └── neo-core/         # Rust runtime foundation
├── engine/
│   ├── c/                # Portable C utilities
│   └── cpp/              # Native engine foundation
├── runtime/
│   ├── swift/            # Swift compatibility experiments
│   └── objective-c/      # Objective-C compatibility experiments
├── services/
│   └── go/               # Developer/service tooling
├── tools/
│   └── python/           # Validation and automation
├── docs/                 # Architecture and design notes
├── tests/
├── Cargo.toml
└── CMakeLists.txt
```

## Build status

The project is in its foundation stage. Initial modules are scaffolding and do not yet provide an iOS-compatible runtime, a complete compositor, or a production-ready Android app.

### Rust core

Requires a Rust toolchain:

```bash
cargo test --workspace
cargo build --workspace
```

### Native C/C++

Requires CMake and a C/C++ compiler:

```bash
cmake -S . -B build
cmake --build build
ctest --test-dir build --output-on-failure
```

### Go tools

```bash
cd services/go
go test ./...
```

### Python checks

```bash
python3 tools/python/check_project.py
```

Android, Swift and Objective-C components have platform-specific toolchain requirements. See [Architecture](docs/ARCHITECTURE.md).

## Device strategy

Initial target: Android ARM64 devices, including low-memory and varied-resolution hardware. Compatibility will be measured through device tests rather than assumed from Android version alone. Android 8.1+ is an investigation target, not a guarantee of support.

## Security and scope

NeoOS runs as an ordinary Android application unless a future, separately reviewed feature explicitly requires elevated privileges. It will not bypass Android's application sandbox or security controls. The host app uses Android's documented APIs and user-granted permissions.

## License

NeoOS project code is intended to be licensed under **GNU Affero General Public License v3.0 (AGPL-3.0)**, subject to the license notices and third-party dependency terms in each component. See [LICENSE](LICENSE).

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md). Do not submit proprietary Apple code, leaked SDKs, copyrighted system assets, or binaries without redistribution rights.
