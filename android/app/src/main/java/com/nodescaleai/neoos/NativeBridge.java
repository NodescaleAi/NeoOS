package com.nodescaleai.neoos;

/** Narrow JNI boundary to the NeoOS native engine. */
public final class NativeBridge {
    private static final boolean AVAILABLE;

    static {
        boolean loaded;
        try {
            System.loadLibrary("neo_jni");
            loaded = true;
        } catch (UnsatisfiedLinkError error) {
            loaded = false;
        }
        AVAILABLE = loaded;
    }

    private NativeBridge() {}

    public static boolean isAvailable() {
        return AVAILABLE;
    }

    public static final int PROTOCOL_VERSION = 1;

    /** True only when the loaded native library speaks this Java bridge protocol. */
    public static boolean isProtocolCompatible() {
        return AVAILABLE && bridgeProtocolVersion() == PROTOCOL_VERSION;
    }

    public static native int bridgeProtocolVersion();
    /** Bit 0: native platform layer; bit 1: native engine metadata. */
    public static native long runtimeCapabilities();
    public static native String platformName();
    public static native String engineName();
    public static native int apiVersion();
}
