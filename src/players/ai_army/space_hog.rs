use crate::engine::prelude::*;
use super::{best_space_direction, safe_directions};

pub struct SpaceHog {
    my_player_id: PlayerId,
}

impl Bot for SpaceHog {
    fn new(args: BotArgs) -> Self {
        SpaceHog { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();

        if let Some(direction) = best_space_direction(self.my_player_id, grid) {
            return direction;
        }

        safe_directions(self.my_player_id, grid)
            .into_iter()
            .next()
            .unwrap_or(Direction::PositiveX)
    }
}
