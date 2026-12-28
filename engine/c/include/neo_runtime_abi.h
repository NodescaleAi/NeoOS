#ifndef NEO_RUNTIME_ABI_H
#define NEO_RUNTIME_ABI_H

#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

#define NEO_RUNTIME_ABI_VERSION 1

/* Status codes returned by initialize/start/stop. */
#define NEO_ABI_OK 0
#define NEO_ABI_ALREADY_INITIALIZED 1
#define NEO_ABI_NOT_READY 2
#define NEO_ABI_CANNOT_RESTART 3
#define NEO_ABI_INTERNAL_ERROR 4

/* Runtime states returned by neo_runtime_state(); -1 means internal error. */
#define NEO_RUNTIME_CREATED 0
#define NEO_RUNTIME_INITIALIZING 1
#define NEO_RUNTIME_READY 2
#define NEO_RUNTIME_RUNNING 3
#define NEO_RUNTIME_STOPPED 4
#define NEO_RUNTIME_FAILED 5

int32_t neo_runtime_initialize(void);
int32_t neo_runtime_start(void);
int32_t neo_runtime_stop(void);
int32_t neo_runtime_state(void);

#ifdef __cplusplus
}
#endif

#endif
