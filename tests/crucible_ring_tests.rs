use sovereign_ring::RingBuffer;

#[test]
fn golden_path_ring_preserves_order_and_eviction() {
    let mut ring = RingBuffer::new(3);
    assert_eq!(ring.push(1), None);
    assert_eq!(ring.push(2), None);
    assert_eq!(ring.push(3), None);
    assert_eq!(ring.push(4), Some(1));
    assert_eq!(ring.recent(2), vec![&3, &4]);
}

#[test]
fn adversarial_red_crucible_zero_capacity_clamped() {
    let mut ring = RingBuffer::new(0);
    assert_eq!(ring.capacity(), 1);
    ring.push("a");
    assert_eq!(ring.push("b"), Some("a"));
    assert_eq!(ring.len(), 1);
}

#[test]
fn environmental_chaos_100k_stream_bounded() {
    let mut ring = RingBuffer::new(64);
    for i in 0..100_000u64 {
        ring.push(i);
    }
    assert_eq!(ring.len(), 64);
    assert_eq!(ring.recent(1), vec![&99_999]);
}
