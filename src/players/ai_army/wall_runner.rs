use crate::engine::prelude::*;
use super::{best_space_direction, safe_directions};

pub struct WallRunner {
    my_player_id: PlayerId,
}

impl Bot for WallRunner {
    fn new(args: BotArgs) -> Self {
        WallRunner { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();
        let head = grid.player_head_position(self.my_player_id);
        let facing = grid.player_head_direction(self.my_player_id);
        let candidates = [
            facing.right_of(),
            facing,
            facing.left_of(),
            facing.right_of().right_of(),
        ];

        let safe = safe_directions(self.my_player_id, grid);
        for direction in candidates {
            if safe.contains(&direction) {
                return direction;
            }
        }

        best_space_direction(self.my_player_id, grid)
            .unwrap_or(Direction::PositiveX)
    }
}
