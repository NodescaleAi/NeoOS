# NeoOS compatibility roadmap

This roadmap separates achievable Android-hosted features from research that would be required for broader binary compatibility. A milestone is complete only when its acceptance checks and CI/device evidence exist.

## Product definition

NeoOS is an independently implemented, Android-hosted runtime and application environment. It is not Apple's iOS, does not replace Android's kernel, and does not bundle Apple's proprietary code, SDKs, frameworks, assets, firmware, or binaries.

The project may implement documented language behavior and independently designed APIs. It must not claim that iOS applications run until a lawful, reproducible compatibility test demonstrates that result.

## Milestones

### M0 — Repository and build foundation
- [x] Rust core crate and safe-code policy
- [x] Portable C/C++ native library and smoke tests
- [x] Go and Python project tooling
- [x] Android Java host and JNI boundary
- [x] Project-owned NeoOS syscall model (not XNU/Mach)
- [ ] CI green on the default branch

### M1 — Android host capability profiles
- [x] Read system-reported physical RAM, Android memory class, low-RAM flag, API level and primary ABI
- [x] Select Lite, Standard or Plus profile conservatively
- [ ] Verify the profile on physical devices
- [ ] Add frame-time and process-memory instrumentation
- [ ] Add a user-selectable Lite mode

Profile policy:
- Lite: low-RAM flag, less than 3 GiB reported RAM, or memory class below 192 MiB.
- Plus: at least 6 GiB reported RAM, memory class at least 256 MiB, and Android API 29+.
- Standard: all other configurations.

Android's reported total RAM is used; swap/virtual RAM is not added to the physical RAM figure. Thresholds are initial heuristics and must be tuned from measurements.

### M2 — Stable host/runtime boundary
- [ ] Version the JNI interface and validate all inputs
- [ ] Add lifecycle/recreation tests
- [ ] Add bounded logging and crash diagnostics
- [ ] Define a versioned message protocol between Java and Rust

### M3 — Independent compatibility APIs
- [ ] Define a small, documented API surface with conformance tests
- [ ] Implement filesystem and process abstractions inside the Android sandbox
- [ ] Add locale, text, accessibility and input abstractions
- [ ] Keep every API independent of proprietary Apple implementation details

### M4 — Runtime research (not an iOS execution claim)
- [ ] Document executable formats and loader requirements at a research level
- [ ] Evaluate open, redistributable runtime components and their licenses
- [ ] Define a lawful test corpus created by the project
- [ ] Publish a compatibility matrix showing exactly which APIs and binaries are supported

An ARM64 CPU alone does not make Apple binaries compatible. Executable format, ABI, dynamic linking, system-call semantics, IPC, frameworks, graphics, signing and platform services are separate requirements. The current NeoOS syscall model is only an internal virtual ABI and does not implement XNU/Mach.

## Device acceptance policy

Every result must include device model, Android release and API level, ABI, build commit, physical-memory report, profile selected, cold-start time, idle/process memory, frame-time observations, and crash/ANR results. Do not infer support from a device's marketed RAM or another model's results.

## Current target device

The Redmi 9 Power configuration supplied by the project owner is 6 GB physical RAM + 2 GB virtual memory and 128 GB storage. Android release/API, ABI, and hardware details remain unverified until captured from the device. The 2 GB virtual-memory extension is not counted as physical RAM. No performance or compatibility pass is claimed yet.
