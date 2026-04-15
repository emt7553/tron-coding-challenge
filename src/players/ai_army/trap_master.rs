use crate::engine::prelude::*;
use super::{best_space_direction, reachable_area, safe_directions};

pub struct TrapMaster {
    my_player_id: PlayerId,
}

impl Bot for TrapMaster {
    fn new(args: BotArgs) -> Self {
        TrapMaster { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();
        let head = grid.player_head_position(self.my_player_id);
        let opponent_head = grid.player_head_position(self.my_player_id.other());

        let candidate = safe_directions(self.my_player_id, grid)
            .into_iter()
            .max_by_key(|direction| {
                let next = head.after_moved(*direction).unwrap();
                let distance_score = GRID_SIZE * 2 - next.manhattan_distance(&opponent_head) as usize;
                let area_score = reachable_area(grid, next);
                distance_score + area_score
            });

        if let Some(direction) = candidate {
            return direction;
        }

        best_space_direction(self.my_player_id, grid)
            .unwrap_or(Direction::PositiveX)
    }
}
