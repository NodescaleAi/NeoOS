# Runtime messaging

NeoOS core provides a bounded, transport-neutral FIFO queue for messages between runtime subsystems.

## Current API

- `RuntimeMessageQueue::new(capacity)` creates a queue with a fixed capacity.
- `send(kind, payload)` validates and enqueues a message, returning a queue-local ID.
- `receive()` removes the oldest message.
- `pending()`, `capacity()`, and `is_empty()` expose queue state.

## Safety and resource limits

- Payloads are limited to 64 KiB.
- Queue capacity must be between 1 and 1,024 messages.
- Queue overflow is reported as an error; messages are never silently dropped.
- IDs increase monotonically and identifier exhaustion is reported.
- The queue is single-thread-owned. A future cross-thread transport must define synchronization and shutdown semantics explicitly.

The fixed limits cap payload storage to at most 64 MiB per queue, excluding small per-message metadata.

## Message categories

| Kind | Purpose |
|---|---|
| `Lifecycle` | Runtime lifecycle events |
| `CapabilityQuery` | Host/runtime capability requests |
| `Diagnostic` | Diagnostic information |
| `HostEvent` | Events originating from the Android host |

## Integration status

This is currently a Rust core API with unit tests. It is **not yet connected to Java/JNI**, and the Java native bridge currently exposes metadata only. The next integration step is a versioned, length-checked C ABI adapter with explicit ownership and error mapping. Do not pass Java object pointers, raw host pointers, or Android file descriptors through message payloads.
