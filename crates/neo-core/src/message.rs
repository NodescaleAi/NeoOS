//! Bounded in-process messages for communication between NeoOS runtime subsystems.
//!
//! This module is transport-neutral. It is not yet exposed through JNI.

use std::collections::VecDeque;

/// Maximum payload accepted by the runtime message queue (64 KiB).
pub const MAX_MESSAGE_PAYLOAD_BYTES: usize = 64 * 1024;
/// Maximum number of messages in one queue.
pub const MAX_QUEUE_CAPACITY: usize = 1024;

/// Stable message categories exchanged by runtime subsystems.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u16)]
pub enum MessageKind {
    Lifecycle = 1,
    CapabilityQuery = 2,
    Diagnostic = 3,
    HostEvent = 4,
}

/// A bounded message with a monotonically assigned queue-local identifier.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RuntimeMessage {
    pub id: u64,
    pub kind: MessageKind,
    pub payload: Vec<u8>,
}

/// Errors produced when a message cannot be queued.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MessageError {
    ZeroCapacity,
    CapacityTooLarge,
    QueueFull,
    PayloadTooLarge,
    IdentifierExhausted,
}

/// FIFO message queue owned by one runtime thread.
#[derive(Debug)]
pub struct RuntimeMessageQueue {
    capacity: usize,
    next_id: u64,
    messages: VecDeque<RuntimeMessage>,
}

impl RuntimeMessageQueue {
    /// Create a queue with a fixed maximum number of pending messages.
    pub fn new(capacity: usize) -> Result<Self, MessageError> {
        if capacity == 0 {
            return Err(MessageError::ZeroCapacity);
        }
        if capacity > MAX_QUEUE_CAPACITY {
            return Err(MessageError::CapacityTooLarge);
        }
        Ok(Self {
            capacity,
            next_id: 1,
            messages: VecDeque::with_capacity(capacity),
        })
    }

    /// Enqueue a message, rejecting oversized payloads and queue overflow.
    pub fn send(
        &mut self,
        kind: MessageKind,
        payload: Vec<u8>,
    ) -> Result<u64, MessageError> {
        if payload.len() > MAX_MESSAGE_PAYLOAD_BYTES {
            return Err(MessageError::PayloadTooLarge);
        }
        if self.messages.len() >= self.capacity {
            return Err(MessageError::QueueFull);
        }
        let id = self.next_id;
        let next_id = id.checked_add(1).ok_or(MessageError::IdentifierExhausted)?;
        self.messages.push_back(RuntimeMessage { id, kind, payload });
        self.next_id = next_id;
        Ok(id)
    }

    /// Remove the oldest pending message.
    pub fn receive(&mut self) -> Option<RuntimeMessage> {
        self.messages.pop_front()
    }

    pub fn pending(&self) -> usize {
        self.messages.len()
    }

    pub fn capacity(&self) -> usize {
        self.capacity
    }

    pub fn is_empty(&self) -> bool {
        self.messages.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::{
        MessageError, MessageKind, RuntimeMessageQueue, MAX_MESSAGE_PAYLOAD_BYTES,
        MAX_QUEUE_CAPACITY,
    };

    #[test]
    fn queue_preserves_fifo_order_and_assigns_ids() {
        let mut queue = RuntimeMessageQueue::new(2).unwrap();
        let first = queue.send(MessageKind::Lifecycle, vec![1]).unwrap();
        let second = queue.send(MessageKind::Diagnostic, vec![2]).unwrap();

        assert_eq!((first, second), (1, 2));
        assert_eq!(queue.receive().unwrap().payload, vec![1]);
        assert_eq!(queue.receive().unwrap().payload, vec![2]);
        assert!(queue.is_empty());
    }

    #[test]
    fn queue_rejects_messages_when_full() {
        let mut queue = RuntimeMessageQueue::new(1).unwrap();
        queue.send(MessageKind::HostEvent, vec![]).unwrap();

        assert_eq!(
            queue.send(MessageKind::HostEvent, vec![]),
            Err(MessageError::QueueFull)
        );
    }

    #[test]
    fn queue_rejects_payloads_over_limit() {
        let mut queue = RuntimeMessageQueue::new(1).unwrap();
        let payload = vec![0; MAX_MESSAGE_PAYLOAD_BYTES + 1];

        assert_eq!(
            queue.send(MessageKind::Diagnostic, payload),
            Err(MessageError::PayloadTooLarge)
        );
        assert_eq!(queue.pending(), 0);
    }

    #[test]
    fn queue_requires_nonzero_capacity() {
        assert!(matches!(
            RuntimeMessageQueue::new(0),
            Err(MessageError::ZeroCapacity)
        ));
    }

    #[test]
    fn queue_rejects_excessive_capacity() {
        assert!(matches!(
            RuntimeMessageQueue::new(MAX_QUEUE_CAPACITY + 1),
            Err(MessageError::CapacityTooLarge)
        ));
    }

    #[test]
    fn receive_from_empty_queue_returns_none() {
        let mut queue = RuntimeMessageQueue::new(1).unwrap();
        assert!(queue.receive().is_none());
    }
}
