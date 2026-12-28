# Low-end Android device profile

## Goal

Make NeoOS usable on modest Android hardware without pretending that every device can run every feature. The first milestone is a lightweight Android-hosted environment, not a replacement mobile operating system and not Apple's iOS 27.

## Device tiers

| Tier | Example capability | NeoOS policy |
|---|---|---|
| Lite | 2 GB RAM, older 64-bit CPU, limited storage | Static/low-motion UI, small assets, no background animation, minimal resident services |
| Standard | 3–4 GB RAM, 64-bit CPU | Normal launcher shell, optional blur and transitions, bounded caches |
| Plus | 6 GB+ RAM, stronger GPU | Enhanced effects can be enabled after capability checks |

These are engineering test profiles, not guaranteed device compatibility claims. Real support is determined by measurements on physical devices.

## Performance rules

1. Keep the host process idle footprint small; load optional modules only when opened.
2. Use a single rendering surface where practical; avoid stacking multiple translucent full-screen layers.
3. Prefer transform/opacity animations and respect reduced-motion settings.
4. Provide a Lite rendering mode with blur, parallax, live wallpapers, and decorative particles disabled.
5. Use vector assets for simple icons and appropriately sized raster assets for photographs.
6. Bound image, font, and decoded-bitmap caches. Release resources when screens leave the foreground.
7. Avoid polling loops. Use lifecycle-aware callbacks and scheduled work only when needed.
8. Keep Rust/C++ calls coarse-grained; do not cross JNI for every frame or UI property.
9. Profile cold start, warm start, idle memory, scrolling frame time, and battery use on real devices.
10. Never claim a performance target has passed until a repeatable device test records it.

## Capability detection

At runtime, inspect Android API level, ABI, available memory, screen density, GPU/rendering support, and power-saving state. Select a conservative profile by default. Let users choose Lite mode manually, but do not promise that a RAM number alone predicts performance.

## Initial acceptance tests

- Launch and return to the home screen without a crash.
- Lite mode starts with decorative motion and blur disabled.
- No unbounded memory growth while opening and closing the same screen repeatedly.
- UI remains usable after Android recreates the host activity.
- Optional modules fail closed and do not prevent the basic shell from starting.
- Record results separately for each tested device, Android version, and ABI.

## Compatibility boundary

NeoOS may provide an iOS-inspired visual language and independently implemented compatibility APIs. It cannot run Apple's actual iOS 27 on generic Android hardware. Apple's documented security architecture relies on Apple-designed hardware features and a signed secure-boot chain; NeoOS must use Android's supported APIs and security model instead. See [Apple Platform Security](https://support.apple.com/guide/security/welcome/web).

## Next implementation milestones

1. Android host build reproducibility and CI.
2. Runtime capability detector and Lite/Standard/Plus profile selection.
3. Lightweight launcher shell with no mandatory blur or live wallpaper.
4. Memory and frame-time instrumentation.
5. Device test matrix and regression reports.
6. Only then: optional compositor effects and additional compatibility APIs.
