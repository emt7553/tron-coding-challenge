use crate::engine::prelude::*;
use super::{best_space_direction, direction_toward_target, nearest_corner, safe_directions};

pub struct CornerHound {
    my_player_id: PlayerId,
}

impl Bot for CornerHound {
    fn new(args: BotArgs) -> Self {
        CornerHound { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();
        let head = grid.player_head_position(self.my_player_id);
        let destination = nearest_corner(head);

        if let Some(direction) = direction_toward_target(self.my_player_id, grid, destination) {
            return direction;
        }

        if let Some(direction) = best_space_direction(self.my_player_id, grid) {
            return direction;
        }

        safe_directions(self.my_player_id, grid)
            .into_iter()
            .next()
            .unwrap_or(Direction::PositiveX)
    }
}
