use crate::engine::prelude::*;
use super::{best_space_direction, closest_safe_direction};

pub struct MirrorMaze {
    my_player_id: PlayerId,
}

impl Bot for MirrorMaze {
    fn new(args: BotArgs) -> Self {
        MirrorMaze { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();
        let opponent_head = grid.player_head_position(self.my_player_id.other());

        if let Some(direction) = closest_safe_direction(self.my_player_id, grid, opponent_head) {
            return direction;
        }

        best_space_direction(self.my_player_id, grid)
            .unwrap_or(Direction::PositiveX)
    }
}
