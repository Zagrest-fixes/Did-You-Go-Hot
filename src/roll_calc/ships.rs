use crate::hole_info::Mass;
use std::hash::{Hash, Hasher};

#[derive(serde::Deserialize, serde::Serialize, Debug, Clone, Copy, PartialEq)]
pub struct Ship {
    pub hot: Mass,
    pub cold: Mass,
    pub speed: f64,
}

impl Hash for Ship {
    fn hash<H: Hasher>(&self, state: &mut H) {
        self.hot.hash(state);
        self.cold.hash(state);
        self.speed.to_bits().hash(state);
    }
}

impl Eq for Ship {}

#[derive(Clone, Copy)]
pub struct AvailabileShips {
    pub ship: Ship,
    pub max_num_out: u8,
    pub max_used: u8,
}

impl Ship {
    pub fn minimum_mass(&self) -> Mass {
        self.cold
    }

    pub fn maximum_mass(&self) -> Mass {
        self.hot
    }
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub enum ShipState {
    Hot,
    Cold,
}

#[derive(Debug, Clone, Copy, Hash, PartialEq, Eq)]
pub struct RollersUsed(RollerOutBacking);

impl RollersUsed {
    pub fn new() -> Self {
        Self(0)
    }

    /// Increments the count for a given ship index (0 to 7)
    pub fn add(&mut self, ship_index: usize) {
        debug_assert!(ship_index < MAX_NUM_ROLLERS, "Too many ship types!");
        let shift = Self::shift(ship_index);
        let current_count = (self.0 >> shift) & 0xFF;

        // Clear the old byte and insert the new byte
        self.0 &= !(0xFF << shift);
        self.0 |= (current_count.strict_add(1)) << shift;
    }

    pub fn sub(&mut self, ship_index: usize) {
        debug_assert!(ship_index < MAX_NUM_ROLLERS, "Too many ship types!");
        let shift = Self::shift(ship_index);
        let current_count = (self.0 >> shift) & 0xFF;

        // Clear the old byte and insert the new byte
        self.0 &= !(0xFF << shift);
        self.0 |= (current_count - 1) << shift;
    }

    /// Gets the count for a given ship index
    pub fn get(&self, ship_index: usize) -> u8 {
        debug_assert!(ship_index < MAX_NUM_ROLLERS, "ship index out of bounds");
        ((self.0 >> (ship_index * 8)) & 0xFF) as u8
    }

    fn shift(ship_index: usize) -> usize {
        ship_index * 8
    }

    pub fn num_rollers_out(&self) -> u16 {
        let mut num = 0;
        for i in 0..MAX_NUM_ROLLERS {
            num += self.get(i) as u16;
        }
        num
    }

    pub fn any_out(&self) -> bool {
        self.num_rollers_out() > 0
    }
}

pub type RollerOutBacking = u64;
pub const MAX_NUM_ROLLERS: usize = size_of::<RollerOutBacking>();
