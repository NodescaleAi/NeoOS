# Native bridge protocol

NeoOS uses a deliberately narrow Java/JNI boundary between the Android host and its native engine.

## Protocol version 1

- Java declares the expected bridge protocol in `NativeBridge.PROTOCOL_VERSION`.
- The native library reports its protocol version through `bridgeProtocolVersion()`.
- The host checks equality before calling the rest of the bridge API.
- A mismatch is displayed as an incompatibility rather than treated as a successful connection.

## Capability bitmask

`runtimeCapabilities()` returns a 64-bit bitmask:

| Bit | Meaning |
|---|---|
| 0 | Native platform layer is present |
| 1 | Native engine metadata API is present |

These bits report compiled bridge capabilities only. They do not claim iOS binary, framework, kernel, graphics, or application compatibility.

## Compatibility rules

- Increment the protocol version when changing method contracts or capability semantics incompatibly.
- Add new capability bits without changing the meaning of existing bits.
- Keep JNI inputs bounded and validate them before crossing into native code.
- Do not pass raw host pointers or Android file descriptors through this API.
- Keep the bridge optional so the Android host can display a diagnostic state if the native library cannot load.

## Validation

The Android CI job compiles the Java host and JNI library for the configured Android ABI matrix. Physical-device validation remains a separate acceptance step.
