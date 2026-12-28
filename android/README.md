# Android host

The Android host will be an ordinary application using documented Android APIs. The first implementation milestone will use Java and a narrow JNI boundary to native libraries.

No root access is required for the standard host application. Android framework access remains subject to platform permissions and application sandbox rules.

The Gradle application module will be added when the Android SDK/Gradle project configuration is introduced.
