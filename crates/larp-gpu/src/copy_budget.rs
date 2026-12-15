//! Optional host-memory allowance for standalone GPU copies. Charge the
//! reservation before creation and keep it on the resource's lifetime tag.
//! This does not change the placement or address of any existing resource.
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};

const MIB: u64 = 1 << 20;
const RESERVE: u64 = 3072 * MIB;
pub(crate) static LIVE: AtomicU64 = AtomicU64::new(0);

pub(crate) fn limit(value: Option<&str>) -> u64 {
    match value {
        Some("128") => 128 * MIB,
        Some("256") => 256 * MIB,
        _ => 0,
    }
}

pub(crate) struct Charge<'a> {
    used: &'a AtomicU64,
    bytes: u64,
}

impl Drop for Charge<'_> {
    fn drop(&mut self) {
        self.used.fetch_sub(self.bytes, Relaxed);
    }
}

/// Keep small, frequently bound objects and the initial working set local.
/// Count outstanding charges against headroom too, so concurrent callers
/// cannot spend the same snapshot of available memory.
pub(crate) fn reserve(
    used: &AtomicU64,
    cap: u64,
    size: u64,
    local: u64,
    headroom: impl FnOnce() -> Option<(u64, u64)>,
) -> Option<Charge<'_>> {
    if cap == 0
        || cap > 256 * MIB
        || local < 256 * MIB
        || !(2 * MIB..=128 * MIB).contains(&size)
        || size % 65536 != 0
        || used.load(Relaxed).saturating_add(size) > cap
    {
        return None;
    }
    let (ram, commit) = headroom()?;
    let ceiling = cap.min(ram.min(commit).saturating_sub(RESERVE));
    used.fetch_update(Relaxed, Relaxed, |n| {
        n.checked_add(size).filter(|&t| t <= ceiling)
    })
    .ok()?;
    Some(Charge { used, bytes: size })
}

#[cfg(test)]
mod tests {
    use super::*;
    const LOCAL: u64 = 256 * MIB;
    fn plenty() -> Option<(u64, u64)> {
        Some((RESERVE + LOCAL, RESERVE + LOCAL))
    }

    #[test]
    fn explicit_opt_in_and_local_floor() {
        for s in [None, Some("0"), Some("512"), Some("1"), Some("128MB")] {
            assert_eq!(limit(s), 0);
        }
        assert_eq!(limit(Some("128")), 128 * MIB);
        assert_eq!(limit(Some("256")), LOCAL);
        let used = AtomicU64::new(0);
        for size in [0, MIB, 2 * MIB + 1, 129 * MIB, u64::MAX] {
            assert!(reserve(&used, LOCAL, size, LOCAL, || panic!()).is_none());
        }
        assert!(reserve(&used, LOCAL, 2 * MIB, LOCAL - 1, plenty).is_none());
    }

    #[test]
    fn respect_both_floors_and_return_charge_on_failure_or_release() {
        let used = AtomicU64::new(0);
        let size = 64 * MIB;
        let low = RESERVE + size - 1;
        for v in [None, Some((low, u64::MAX)), Some((u64::MAX, low))] {
            assert!(reserve(&used, LOCAL, size, LOCAL, || v).is_none());
        }
        let held = reserve(&used, LOCAL, size, LOCAL, plenty).unwrap();
        assert!(reserve(&used, LOCAL, size, LOCAL, || Some((low + 1, low + 1))).is_none());
        assert_eq!(used.load(Relaxed), size);
        drop(held);
        assert_eq!(used.load(Relaxed), 0);
    }

    #[test]
    fn simultaneous_creations_share_one_limit() {
        let used = AtomicU64::new(0);
        std::thread::scope(|s| {
            let jobs: Vec<_> = (0..12)
                .map(|_| s.spawn(|| reserve(&used, LOCAL, 64 * MIB, LOCAL, plenty)))
                .collect();
            let held: Vec<_> = jobs.into_iter().filter_map(|j| j.join().unwrap()).collect();
            assert_eq!(held.len(), 4);
            assert_eq!(used.load(Relaxed), LOCAL);
        });
        assert_eq!(used.load(Relaxed), 0);
    }
}
