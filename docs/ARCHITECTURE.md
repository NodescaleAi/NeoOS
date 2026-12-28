# NeoOS architecture

## Product boundary

NeoOS is an application-hosted compatibility platform on Android, not a replacement Android kernel and not Apple's iOS. The project will not bundle Apple's proprietary kernel, frameworks, SDKs, assets, or application binaries. Compatibility means independently implementing selected documented language/runtime behavior and APIs.

## Process model

The Android application is the host process. Rust coordinates NeoOS-owned subsystems. C and C++ provide portable native libraries behind narrow C ABI boundaries. Java owns Android lifecycle, permissions, and framework integration. Future Swift and Objective-C components must be independently built and tested; they are not assumed to provide iOS framework compatibility.

## Subsystems

- **NeoCore (Rust):** lifecycle, configuration, subsystem registry, diagnostics.
- **NeoNative (C/C++):** portable platform interfaces and engine primitives.
- **NeoBridge (Java/JNI):** explicit Android host boundary.
- **NeoGraphics:** later rendering abstraction; backend selected after device capability testing.
- **NeoCompat:** documented, independently implemented APIs.
- **NeoServices (Go):** developer tools and selected isolated services.
- **NeoTest (Python):** repository validation and device test orchestration.

## Portability

ARM64 is the first investigation target. Android 8.1+ is a target for compatibility evaluation, not a guarantee. Each feature must declare its minimum API level and test coverage. 32-bit ARM and other ABIs are separate milestones.

## Security

- Run under Android application sandbox by default.
- Request only permissions needed for a user-visible feature.
- Do not bypass platform security controls.
- Keep native interfaces small and validate all inputs crossing FFI/JNI boundaries.
- Avoid unsafe Rust unless a reviewed, documented boundary requires it.

## Current status

The repository currently contains initial Rust lifecycle primitives, portable C/C++ smoke-test code, a Go tooling stub, and Python structure validation. Android, graphics, Swift and Objective-C are planning/scaffolding only.
