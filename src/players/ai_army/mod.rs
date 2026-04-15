use crate::engine::prelude::*;
use std::collections::{HashSet, VecDeque};

mod space_hog;
mod corner_hound;
mod mirror_maze;
mod trap_master;
mod wall_runner;
mod shadow_stalker;
mod shadow_bot;
mod corridor_trap_bot;
mod voronoi_bot;
mod wallcutter_bot;
mod berserker_bot;
mod vulture_bot;

pub use space_hog::SpaceHog;
pub use corner_hound::CornerHound;
pub use mirror_maze::MirrorMaze;
pub use trap_master::TrapMaster;
pub use wall_runner::WallRunner;
pub use shadow_stalker::ShadowStalker;
pub use shadow_bot::ShadowBot;
pub use corridor_trap_bot::CorridorTrapBot;
pub use voronoi_bot::VoronoiBot;
pub use wallcutter_bot::WallCutterBot;
pub use berserker_bot::BerserkerBot;
pub use vulture_bot::VultureBot;

fn safe_directions(player: PlayerId, grid: &Grid) -> Vec<Direction> {
    let head = grid.player_head_position(player);

    Direction::all()
        .filter(|direction| {
            head
                .after_moved(*direction)
                .map(|pos| pos.is_empty(grid))
                .unwrap_or(false)
        })
        .collect()
}

fn reachable_area(grid: &Grid, start: GridPosition) -> usize {
    let mut visited = HashSet::new();
    let mut frontier = VecDeque::new();

    if !start.is_empty(grid) {
        return 0;
    }

    visited.insert(start);
    frontier.push_back(start);

    while let Some(pos) = frontier.pop_front() {
        for neighbor in pos.neighbors() {
            if visited.contains(&neighbor) {
                continue;
            }
            if neighbor.is_empty(grid) {
                visited.insert(neighbor);
                frontier.push_back(neighbor);
            }
        }
    }

    visited.len()
}

fn direction_toward_target(
    player: PlayerId,
    grid: &Grid,
    target: GridPosition,
) -> Option<Direction> {
    let head = grid.player_head_position(player);
    safe_directions(player, grid)
        .into_iter()
        .min_by_key(|direction| {
            let next = head.after_moved(*direction).unwrap();
            next.manhattan_distance(&target)
        })
}

fn best_space_direction(player: PlayerId, grid: &Grid) -> Option<Direction> {
    let head = grid.player_head_position(player);
    safe_directions(player, grid)
        .into_iter()
        .max_by_key(|direction| {
            let next = head.after_moved(*direction).unwrap();
            reachable_area(grid, next)
        })
}

fn closest_safe_direction(player: PlayerId, grid: &Grid, target: GridPosition) -> Option<Direction> {
    let head = grid.player_head_position(player);
    safe_directions(player, grid)
        .into_iter()
        .min_by_key(|direction| {
            let next = head.after_moved(*direction).unwrap();
            next.manhattan_distance(&target)
        })
}

fn corner_targets() -> [GridPosition; 4] {
    [
        GridPosition::new(0, 0).unwrap(),
        GridPosition::new(0, GRID_SIZE - 1).unwrap(),
        GridPosition::new(GRID_SIZE - 1, 0).unwrap(),
        GridPosition::new(GRID_SIZE - 1, GRID_SIZE - 1).unwrap(),
    ]
}

fn nearest_corner(head: GridPosition) -> GridPosition {
    corner_targets()
        .into_iter()
        .min_by_key(|corner| corner.manhattan_distance(&head))
        .unwrap()
}
