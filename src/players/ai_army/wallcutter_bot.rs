use crate::engine::prelude::*;
use std::collections::VecDeque;

pub struct WallCutterBot {
    my_player_id: PlayerId,
}

impl Bot for WallCutterBot {
    fn new(args: BotArgs) -> Self {
        Self { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();
        let my_pos = grid.player_head_position(self.my_player_id);
        let opp_pos = grid.player_head_position(self.my_player_id.other());

        let safe_dirs: Vec<(Direction, GridPosition)> = Direction::all()
            .filter_map(|d| {
                my_pos
                    .after_moved(d)
                    .filter(|p| p.is_empty(grid))
                    .map(|p| (d, p))
            })
            .collect();

        if safe_dirs.is_empty() {
            return Direction::PositiveX;
        }
        if safe_dirs.len() == 1 {
            return safe_dirs[0].0;
        }

        let mut best_dir = safe_dirs[0].0;
        let mut best_score = i32::MIN;

        for &(dir, new_pos) in &safe_dirs {
            let (my_t, opp_t) = voronoi_territory(grid, new_pos, opp_pos);
            let territory = my_t as i32 - opp_t as i32;

            let territory_score = territory * 1000;
            let wall_dist = (new_pos.x().min(GRID_SIZE - 1 - new_pos.x()))
                .min(new_pos.y().min(GRID_SIZE - 1 - new_pos.y())) as i32;
            let wall_penalty = if wall_dist <= 2 { -500 } else { wall_dist * 10 };
            let center = (10i32 - center_dist(new_pos) as i32) * 15;
            let opp_adj = if new_pos.neighbors().any(|n| n == opp_pos) { -200 } else { 0 };
            let safety = open_neighbors(grid, new_pos) as i32 * 10;

            let score = territory_score + wall_penalty + center + opp_adj + safety;
            if score > best_score {
                best_score = score;
                best_dir = dir;
            }
        }

        best_dir
    }
}

fn voronoi_territory(grid: &Grid, my_start: GridPosition, opp_start: GridPosition) -> (usize, usize) {
    let mut visited = [false; GRID_SIZE * GRID_SIZE];
    let mut mq = VecDeque::new();
    let mut oq = VecDeque::new();

    visited[my_start.i()] = true;
    visited[opp_start.i()] = true;
    mq.push_back(my_start);
    oq.push_back(opp_start);

    let mut my_count = 0usize;
    let mut opp_count = 0usize;

    loop {
        let m = bfs_expand(grid, &mut mq, &mut visited);
        let o = bfs_expand(grid, &mut oq, &mut visited);
        my_count += m;
        opp_count += o;
        if m == 0 && o == 0 {
            break;
        }
    }

    (my_count, opp_count)
}

fn bfs_expand(grid: &Grid, queue: &mut VecDeque<GridPosition>, visited: &mut [bool; GRID_SIZE * GRID_SIZE]) -> usize {
    let n = queue.len();
    let mut count = 0;
    for _ in 0..n {
        let pos = queue.pop_front().unwrap();
        for nb in pos.neighbors() {
            let idx = nb.i();
            if !visited[idx] && nb.is_empty(grid) {
                visited[idx] = true;
                queue.push_back(nb);
                count += 1;
            }
        }
    }
    count
}

fn open_neighbors(grid: &Grid, pos: GridPosition) -> usize {
    pos.neighbors().filter(|n| n.is_empty(grid)).count()
}

fn center_dist(pos: GridPosition) -> u8 {
    let c = GRID_SIZE / 2;
    (pos.x() as i8 - c as i8).abs() as u8 + (pos.y() as i8 - c as i8).abs() as u8
}
