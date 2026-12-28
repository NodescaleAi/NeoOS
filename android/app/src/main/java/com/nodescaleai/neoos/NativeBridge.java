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

    public static native String platformName();
    public static native String engineName();
    public static native int apiVersion();
}
