//! Optional placement policy for whole geometry buffers. All quantities are bytes.
//! No D3D dependencies: these tests run directly on Linux as well as Windows.
const MIB: u64 = 1 << 20;
const ALL_THREE: u64 = 768 * MIB;
const FOUR: u64 = 1024 * MIB;
const RESERVE: u64 = 3 * 1024 * MIB;

pub(crate) fn limit(value: Option<&str>) -> u64 {
    match value {
        Some("256") => 256 * MIB,
        Some("512") => 512 * MIB,
        Some("768") => ALL_THREE,
        Some("1024") => FOUR,
        _ => 0,
    }
}

/// The two smallest profiles keep the first slab in VRAM. Larger
/// profiles can include the first one. When adding a fourth shared
/// slab, leave another slab of headroom for concurrent streaming.
/// Never relocate a live allocation or change its GPU address.
pub(crate) fn eligible(
    limit: u64,
    slab: u64,
    local: u64,
    shared: u64,
    free_ram: Option<u64>,
    free_commit: Option<u64>,
) -> bool {
    let reserve = if shared >= ALL_THREE {
        RESERVE + 256 * MIB
    } else {
        RESERVE
    };
    slab == 256 * MIB
        && (local >= slab || matches!(limit, ALL_THREE | FOUR))
        && (limit == slab || limit == 2 * slab || matches!(limit, ALL_THREE | FOUR))
        && limit.saturating_sub(shared) >= slab
        && [free_ram, free_commit]
            .into_iter()
            .all(|free| free.is_some_and(|n| n.saturating_sub(slab) >= reserve))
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
            Some("1280"),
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
    fn three_shared_slabs_are_an_explicit_opt_in() {
        let cap = limit(Some("768"));
        assert_eq!(cap, 3 * SLAB);
        for n in 0..3 {
            assert!(eligible(cap, SLAB, 0, n * SLAB, FREE, FREE));
        }
        assert!(!eligible(cap, SLAB, 0, 3 * SLAB, FREE, FREE));
        assert!(!eligible(cap, SLAB, SLAB, 3 * SLAB, FREE, FREE));
        assert!(!eligible(cap, SLAB, 0, u64::MAX, FREE, FREE));
        assert!(!eligible(cap, SLAB / 2, 0, 0, FREE, FREE));
        assert!(!eligible(5 * SLAB, SLAB, SLAB, 0, FREE, FREE));
        assert!(!eligible(SLAB, SLAB, 0, 0, FREE, FREE));
    }

    #[test]
    fn shared_first_slab_still_reserves_three_gib() {
        for value in [None, Some(0), Some(RESERVE + SLAB - 1)] {
            assert!(!eligible(ALL_THREE, SLAB, 0, 0, value, FREE));
            assert!(!eligible(ALL_THREE, SLAB, 0, 0, FREE, value));
        }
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

#[cfg(test)]
mod fourth_slab_tests {
    use super::*;
    const SLAB: u64 = 256 * MIB;
    const NEEDED: u64 = RESERVE + 2 * SLAB;
    #[test]
    fn cafe_transition_keeps_the_fourth_slab_off_the_card() {
        let cap = limit(Some("1024"));
        assert_eq!(cap, FOUR);
        let free = Some(3921 * MIB);
        for current in 0..4 {
            assert!(eligible(cap, SLAB, 0, current * SLAB, free, free));
        }
        assert!(!eligible(ALL_THREE, SLAB, 0, ALL_THREE, free, free));
        assert!(!eligible(cap, SLAB, 0, FOUR, free, free));
        assert!(!eligible(cap, SLAB, SLAB, FOUR, free, free));
        assert!(!eligible(cap, SLAB, 0, ALL_THREE + 1, free, free));
        assert!(!eligible(cap, SLAB / 2, SLAB, 0, free, free));
    }

    #[test]
    fn fourth_slab_requires_extra_physical_and_commit_headroom() {
        let ok = Some(NEEDED);
        assert!(eligible(FOUR, SLAB, 0, ALL_THREE, ok, ok));
        for low in [None, Some(0), Some(NEEDED - 1)] {
            assert!(!eligible(FOUR, SLAB, 0, ALL_THREE, low, ok));
            assert!(!eligible(FOUR, SLAB, 0, ALL_THREE, ok, low));
        }
    }
}
