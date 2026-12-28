# NeoOS device test matrix

Record one row per physical device and test run. Do not mark a device supported based on emulator-only results.

| Device model | Android/API | ABI | RAM class | Profile | Cold start | Idle memory | UI/frame result | Crash-free loops | Result |
|---|---|---|---|---|---:|---:|---|---:|---|
| Pending | Pending | Pending | Lite | Lite | — | — | — | — | Not tested |

## Test procedure

1. Install the same debug/release build on each device.
2. Record device model, Android version/API, ABI, and available memory.
3. Test first launch, repeat launch, activity recreation, screen navigation, and returning to Android.
4. Repeat the same navigation cycle at least 20 times.
5. Record crashes, ANRs, memory trend, and visible stutter.
6. Repeat with Lite mode and default mode.
7. Attach logs and build commit SHA to the test report.

## Result labels

- **Not tested:** no physical-device evidence.
- **Pass:** all defined acceptance checks passed on this exact device/build.
- **Partial:** basic shell works, but one or more optional features fail.
- **Fail:** crash, ANR, data loss, or unusable core navigation.

Never generalize one device's result to every phone with the same RAM amount.
