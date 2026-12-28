#include <jni.h>
#include "neo_engine.hpp"
#include "neo_platform.h"

extern "C" JNIEXPORT jstring JNICALL
Java_com_nodescaleai_neoos_NativeBridge_platformName(JNIEnv *env, jclass clazz) {
    (void)clazz;
    return env->NewStringUTF(neo_platform_name());
}

extern "C" JNIEXPORT jstring JNICALL
Java_com_nodescaleai_neoos_NativeBridge_engineName(JNIEnv *env, jclass clazz) {
    (void)clazz;
    const neo::EngineInfo info = neo::engine_info();
    return env->NewStringUTF(info.name.data());
}

extern "C" JNIEXPORT jint JNICALL
Java_com_nodescaleai_neoos_NativeBridge_apiVersion(JNIEnv *env, jclass clazz) {
    (void)env;
    (void)clazz;
    return static_cast<jint>(neo_platform_api_version());
}

extern "C" JNIEXPORT jint JNICALL
Java_com_nodescaleai_neoos_NativeBridge_bridgeProtocolVersion(JNIEnv *env, jclass clazz) {
    (void)env;
    (void)clazz;
    return 1;
}

extern "C" JNIEXPORT jlong JNICALL
Java_com_nodescaleai_neoos_NativeBridge_runtimeCapabilities(JNIEnv *env, jclass clazz) {
    (void)env;
    (void)clazz;
    // Bit 0: native platform layer; bit 1: native engine metadata.
    return static_cast<jlong>(0x3);
}
