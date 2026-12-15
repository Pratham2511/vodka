//! Optional placement policy for whole geometry buffers. All quantities are bytes.
//! No D3D dependencies: these tests run directly on Linux as well as Windows.
const MIB: u64 = 1 << 20;
const RESERVE: u64 = 3 * 1024 * MIB;

pub(crate) fn limit(value: Option<&str>) -> u64 {
    match value {
        Some("256") => 256 * MIB,
        Some("512") => 512 * MIB,
        _ => 0,
    }
}

/// Only consider whole slabs after one slab's worth of local geometry.
/// Never relocate a live allocation or change its GPU address.
pub(crate) fn eligible(
    limit: u64,
    slab: u64,
    local: u64,
    shared: u64,
    free_ram: Option<u64>,
    free_commit: Option<u64>,
) -> bool {
    slab > 0
        && local >= slab
        && limit.saturating_sub(shared) >= slab
        && [free_ram, free_commit]
            .into_iter()
            .all(|free| free.is_some_and(|n| n.saturating_sub(slab) >= RESERVE))
}

#[cfg(test)]
mod tests {
    use super::*;
    const SLAB: u64 = 256 * MIB;
    const FREE: Option<u64> = Some(RESERVE + SLAB);

    #[test]
    fn opt_in_is_explicit_and_bounded() {
        for s in [
            None,
            Some("0"),
            Some("1"),
            Some("-1"),
            Some("1024"),
            Some("512MB"),
        ] {
            assert_eq!(limit(s), 0);
        }
        assert_eq!(limit(Some("256")), SLAB);
        assert_eq!(limit(Some("512")), 2 * SLAB);
        assert!(!eligible(0, SLAB, SLAB, 0, FREE, FREE));
    }

    #[test]
    fn keep_first_slab_local_and_bound_live_shared_bytes() {
        let ok = |local, shared| eligible(2 * SLAB, SLAB, local, shared, FREE, FREE);
        assert!(!ok(0, 0));
        assert!(ok(SLAB, 0));
        assert!(ok(SLAB, SLAB));
        assert!(!ok(SLAB, SLAB + 1));
        assert!(!ok(SLAB, u64::MAX));
    }

    #[test]
    fn reject_missing_or_low_memory() {
        for value in [None, Some(0), Some(RESERVE + SLAB - 1)] {
            assert!(!eligible(SLAB, SLAB, SLAB, 0, value, FREE));
            assert!(!eligible(SLAB, SLAB, SLAB, 0, FREE, value));
        }
        assert!(eligible(SLAB, SLAB, SLAB, 0, FREE, FREE));
    }
}
