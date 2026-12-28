cmake_minimum_required(VERSION 3.16)
project(NeoOSNative VERSION 0.1.0 LANGUAGES C CXX)

set(CMAKE_C_STANDARD 11)
set(CMAKE_C_STANDARD_REQUIRED ON)
set(CMAKE_C_EXTENSIONS OFF)
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

add_library(neo_native STATIC
    engine/c/src/neo_platform.c
    engine/cpp/src/neo_engine.cpp
)
target_include_directories(neo_native PUBLIC
    engine/c/include
    engine/cpp/include
)

if(ANDROID)
    # JNI bridge includes C++ engine headers; compile it with the C++ frontend.
    set_source_files_properties(android/app/src/main/cpp/neo_jni.c PROPERTIES LANGUAGE CXX)
    add_library(neo_jni SHARED android/app/src/main/cpp/neo_jni.c)
    target_link_libraries(neo_jni PRIVATE neo_native)
endif()

include(CTest)
if(BUILD_TESTING AND NOT ANDROID)
    add_executable(neo_native_tests tests/native_tests.cpp)
    target_link_libraries(neo_native_tests PRIVATE neo_native)
    add_test(NAME neo_native_tests COMMAND neo_native_tests)
endif()
