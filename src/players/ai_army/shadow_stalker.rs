use crate::engine::prelude::*;
use super::{best_space_direction, safe_directions};

pub struct ShadowStalker {
    my_player_id: PlayerId,
}

impl Bot for ShadowStalker {
    fn new(args: BotArgs) -> Self {
        ShadowStalker { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();
        let head = grid.player_head_position(self.my_player_id);
        let opponent_head = grid.player_head_position(self.my_player_id.other());
        let safe = safe_directions(self.my_player_id, grid);

        let close_target = safe
            .iter()
            .filter(|direction| {
                let next = head.after_moved(**direction).unwrap();
                next.manhattan_distance(&opponent_head) <= 3
            })
            .copied()
            .next();

        if let Some(direction) = close_target {
            return direction;
        }

        best_space_direction(self.my_player_id, grid)
            .unwrap_or(Direction::PositiveX)
    }
}
