use crate::hole_info::{Mass, MassRange, mr};

pub fn update_max_range_from_crit(possible_mass: &MassRange, max_mass_range: &MassRange) -> MassRange {
    // +1 because if its shrink the threshold is ever so slightly more than it is.
    let minimum_shrink_threshold = possible_mass.least;
    let smallest_possible_hole = minimum_shrink_threshold * 10 + 1;
    mr(
        smallest_possible_hole.max(max_mass_range.least),
        max_mass_range.most,
    )
}

pub fn update_max_range_from_shrink(
    possible_mass: &MassRange,
    max_mass_range: &MassRange,
) -> MassRange {
    let largest_crit_threshold = possible_mass.most;
    let largest_possible_hole = largest_crit_threshold * 10;

    // +1 because if its shrink the threshold is ever so slightly more than it is.
    let minimum_shrink_threshold = possible_mass.least;
    let smallest_possible_hole = minimum_shrink_threshold * 2 + 1;
    mr(
        smallest_possible_hole.max(max_mass_range.least),
        largest_possible_hole.min(max_mass_range.most),
    )
}

pub fn update_max_range_from_full(possible_mass: &MassRange, max_mass_range: &MassRange) -> MassRange {
    let largest_shrink_threshold = possible_mass.most;
    let largest_possible_hole = largest_shrink_threshold * 2;
    mr(
        max_mass_range.least,
        largest_possible_hole.min(max_mass_range.most),
    )
}

pub fn update_max_range_from_closed(
    _possible_mass: &MassRange,
    max_mass_range: &MassRange,
) -> MassRange {
    *max_mass_range
}

pub fn full_range(max_size_range: &MassRange) -> MassRange {
    let smallest_non_shrink = max_size_range.least / 2;
    mr(smallest_non_shrink, max_size_range.most)
}

pub fn shrink_range(max_size_range: &MassRange) -> MassRange {
    let largest_shrink = max_size_range.most / 2 - 1;
    let smallest_non_crit = max_size_range.least / 10;
    mr(smallest_non_crit, largest_shrink)
}

pub fn crit_range(max_size_range: &MassRange) -> MassRange {
    let largest_crit = max_size_range.most / 10 - 1;
    mr(1, largest_crit)
}

pub fn closed_range() -> MassRange {
    mr(Mass::MIN, 0)
}

pub fn overlap(range1: &MassRange, range2: &MassRange) -> MassRange {
    mr(range1.least.max(range2.least), range1.most.min(range2.most))
}