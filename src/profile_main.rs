use did_you_go_hot::hole_info::HoleInfo;
use did_you_go_hot::roll_calc;
use did_you_go_hot::roll_calc::ships::{AvailabileShips, RollersUsed, Ship};
use did_you_go_hot::roll_calc::{HoleState, Priorities, Quality, RollState, get_best_roll_chart};

fn main() {
    let hole = HoleInfo::from_kg(2_000_000_000);
    let num_polos = 6;
    let start_state = HoleState::Full;
    let available_rollers = [
        AvailabileShips {
            ship: Ship {
                hot: 301_200_000,
                cold: 201_200_000,
                speed: 100.0,
            },
            max_num_out: 99,
            max_used: 3,
        },
        AvailabileShips {
            ship: Ship {
                hot: 126_000_000,
                cold: 26_000_000,
                speed: 100.0,
            },
            max_num_out: 99,
            max_used: 1,
        },
    ];

    let rollers_out = RollersUsed::new();
    let state = RollState {
        remaining_mass: hole.mass_range(start_state),
        rollers_out,
        max_size_range: hole.max_range,
        highest_hole_state: start_state,
        used_ships: RollersUsed::new(),
    };
    let priorities = Priorities::new(vec![
        Quality::ROProbability,
        Quality::AvgNumPasses,
        Quality::MaxOut,
    ])
    .unwrap();
    let num_gigabytes = 16;
    let num_bytes = Some(num_gigabytes * 1024 * 1024 * 1024);
    let mut plans = get_best_roll_chart(
        &available_rollers,
        state,
        start_state,
        &priorities,
        num_bytes,
        roll_calc::PolorizationGuide::UpTo(num_polos),
        0,
    );
    for plan in plans {
        if let Some((chart, qualities)) = plan {
            println!(
                "{}% {} {} {}",
                qualities.roll_out_probability * 100.,
                qualities.average_num_passes,
                qualities.max_num_out,
                qualities.num_polorizations,
            );
        } else {
            println!("None")
        }
    }
}
