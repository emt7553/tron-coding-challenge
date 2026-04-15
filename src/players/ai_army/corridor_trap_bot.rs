use crate::engine::prelude::*;
use std::collections::VecDeque;

pub struct CorridorTrapBot {
    my_player_id: PlayerId,
    last_direction: Direction,
}

impl Bot for CorridorTrapBot {
    fn new(args: BotArgs) -> Self {
        Self {
            my_player_id: args.my_player(),
            last_direction: if args.my_player().is_o() {
                Direction::NegativeX
            } else {
                Direction::PositiveX
            },
        }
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
            self.last_direction = safe_dirs[0].0;
            return safe_dirs[0].0;
        }

        let mut best_dir = safe_dirs[0].0;
        let mut best_score = i32::MIN;

        for &(dir, new_pos) in &safe_dirs {
            let (my_t, opp_t) = voronoi_territory(grid, new_pos, opp_pos, &[new_pos]);
            let territory = my_t as i32 - opp_t as i32;

            let continuation = if dir == self.last_direction { 400 } else { 0 };
            let walls = pos_adjacent_walls(grid, new_pos) as i32;
            let wall_extension = walls * 200;

            let open_nbrs = open_neighbors(grid, new_pos) as i32;
            let corridor_score = match open_nbrs {
                1 => 300,
                2 => 150,
                3 => -100,
                _ => -300,
            };

            let territory_score = territory * 50;
            let adj = if new_pos.neighbors().any(|n| n == opp_pos) { -100 } else { 0 };

            let score = continuation + wall_extension + corridor_score + territory_score + adj;

            if score > best_score {
                best_score = score;
                best_dir = dir;
            }
        }

        self.last_direction = best_dir;
        best_dir
    }
}

fn voronoi_territory(grid: &Grid, my_start: GridPosition, opp_start: GridPosition, extra_blocked: &[GridPosition]) -> (usize, usize) {
    let mut visited = [false; GRID_SIZE * GRID_SIZE];
    let mut my_queue = VecDeque::new();
    let mut opp_queue = VecDeque::new();

    visited[my_start.i()] = true;
    visited[opp_start.i()] = true;
    for &pos in extra_blocked {
        visited[pos.i()] = true;
    }

    my_queue.push_back(my_start);
    opp_queue.push_back(opp_start);

    let mut my_count = 0usize;
    let mut opp_count = 0usize;

    loop {
        let m = bfs_expand(grid, &mut my_queue, &mut visited);
        let o = bfs_expand(grid, &mut opp_queue, &mut visited);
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

fn pos_adjacent_walls(grid: &Grid, pos: GridPosition) -> usize {
    pos.neighbors().filter(|n| n.is_not_empty(grid)).count()
}
