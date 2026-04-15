use crate::engine::prelude::*;
use std::collections::VecDeque;

pub struct ShadowBot {
    my_player_id: PlayerId,
}

impl Bot for ShadowBot {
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

        let opp_target = find_farthest_cell(grid, opp_pos);

        let mut best_dir = safe_dirs[0].0;
        let mut best_score = i32::MIN;

        for &(dir, new_pos) in &safe_dirs {
            let (my_t, opp_t) = voronoi_territory(grid, new_pos, opp_pos);
            let territory = my_t as i32 - opp_t as i32;

            let my_dist_to_target = bfs_distance(grid, new_pos, opp_target);
            let opp_dist_to_target = bfs_distance(grid, opp_pos, opp_target);
            let interception = (opp_dist_to_target as i32 - my_dist_to_target as i32) * 80;

            let adjacent_walls = pos_adjacent_walls(grid, new_pos) as i32;
            let bottleneck = adjacent_walls * 15;

            let territory_score = territory * 100;
            let safety = open_neighbors(grid, new_pos) as i32 * 10;
            let adj_penalty = if new_pos.neighbors().any(|n| n == opp_pos) {
                -150
            } else {
                0
            };

            let score = interception + bottleneck + territory_score + safety + adj_penalty;

            if score > best_score {
                best_score = score;
                best_dir = dir;
            }
        }

        best_dir
    }
}

fn find_farthest_cell(grid: &Grid, start: GridPosition) -> GridPosition {
    let mut visited = [false; GRID_SIZE * GRID_SIZE];
    let mut queue = VecDeque::new();

    visited[start.i()] = true;
    queue.push_back(start);

    let mut farthest = start;
    let mut max_dist = 0usize;
    let mut dist = 0usize;

    while !queue.is_empty() {
        let layer_size = queue.len();
        for _ in 0..layer_size {
            let pos = queue.pop_front().unwrap();
            if pos != start && pos.is_empty(grid) {
                farthest = pos;
                max_dist = dist;
            }
            for nb in pos.neighbors() {
                let idx = nb.i();
                if !visited[idx] && nb.is_empty(grid) {
                    visited[idx] = true;
                    queue.push_back(nb);
                }
            }
        }
        dist += 1;
    }

    farthest
}

fn bfs_distance(grid: &Grid, start: GridPosition, target: GridPosition) -> usize {
    if start == target {
        return 0;
    }

    let mut visited = [false; GRID_SIZE * GRID_SIZE];
    let mut queue = VecDeque::new();

    visited[start.i()] = true;
    queue.push_back((start, 0usize));

    while let Some((pos, d)) = queue.pop_front() {
        for nb in pos.neighbors() {
            if nb == target {
                return d + 1;
            }
            let idx = nb.i();
            if !visited[idx] && nb.is_empty(grid) {
                visited[idx] = true;
                queue.push_back((nb, d + 1));
            }
        }
    }

    500
}

fn pos_adjacent_walls(grid: &Grid, pos: GridPosition) -> usize {
    pos.neighbors().filter(|n| n.is_not_empty(grid)).count()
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
