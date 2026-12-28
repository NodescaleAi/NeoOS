#include <jni.h>
#include "neo_engine.hpp"
#include "neo_platform.h"

JNIEXPORT jstring JNICALL
Java_com_nodescaleai_neoos_NativeBridge_platformName(JNIEnv *env, jclass clazz) {
    (void)clazz;
    return (*env)->NewStringUTF(env, neo_platform_name());
}

JNIEXPORT jstring JNICALL
Java_com_nodescaleai_neoos_NativeBridge_engineName(JNIEnv *env, jclass clazz) {
    (void)clazz;
    const neo::EngineInfo info = neo::engine_info();
    return (*env)->NewStringUTF(env, info.name.data());
}

JNIEXPORT jint JNICALL
Java_com_nodescaleai_neoos_NativeBridge_apiVersion(JNIEnv *env, jclass clazz) {
    (void)env;
    (void)clazz;
    return (jint)neo_platform_api_version();
}
