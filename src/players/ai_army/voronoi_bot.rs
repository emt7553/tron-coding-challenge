use crate::engine::prelude::*;
use std::collections::VecDeque;

pub struct VoronoiBot {
    my_player_id: PlayerId,
}

impl Bot for VoronoiBot {
    fn new(args: BotArgs) -> Self {
        VoronoiBot { my_player_id: args.my_player() }
    }

    fn next_action(&mut self, game_state: &GameState) -> Direction {
        let grid = game_state.current_grid();
        let my_pos = grid.player_head_position(self.my_player_id);
        let opp_pos = grid.player_head_position(self.my_player_id.other());
        let turn = game_state.current_time();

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

        let (cur_my_t, cur_opp_t) = voronoi_territory(grid, my_pos, opp_pos, &[]);
        let mut best_dir = safe_dirs[0].0;
        let mut best_score = i32::MIN;

        for &(dir, new_pos) in &safe_dirs {
            let opp_moves: Vec<GridPosition> = Direction::all()
                .filter_map(|d| {
                    opp_pos
                        .after_moved(d)
                        .filter(|p| p.is_empty(grid) && *p != new_pos)
                })
                .collect();

            if opp_moves.is_empty() {
                return dir;
            }

            let (aft_my_t, aft_opp_t) = voronoi_territory(grid, new_pos, opp_pos, &[new_pos]);
            let mut worst_voronoi = i32::MAX;

            for &opp_new_pos in &opp_moves {
                let second_moves: Vec<GridPosition> = Direction::all()
                    .filter_map(|d| {
                        new_pos
                            .after_moved(d)
                            .filter(|p| p.is_empty(grid) && *p != opp_new_pos)
                    })
                    .collect();

                if second_moves.is_empty() {
                    worst_voronoi = worst_voronoi.min(-5000);
                    continue;
                }

                let best_second = second_moves
                    .iter()
                    .map(|&pos2| {
                        let (my_t2, opp_t2) = voronoi_territory(grid, pos2, opp_new_pos, &[new_pos]);
                        my_t2 as i32 - opp_t2 as i32
                    })
                    .max()
                    .unwrap_or(i32::MIN / 2);

                worst_voronoi = worst_voronoi.min(best_second);
            }

            let adj_to_opp = new_pos.neighbors().any(|n| n == opp_pos);
            let territory_ratio = cur_my_t as f32 / cur_opp_t.max(1) as f32;
            let adj_penalty: i32 = if adj_to_opp {
                if territory_ratio > 1.3 {
                    -50
                } else if territory_ratio > 1.0 {
                    -150
                } else {
                    -300
                }
            } else {
                0
            };

            let open_nbrs = open_neighbor_count(grid, new_pos) as i32;
            let dist = new_pos.manhattan_distance(&opp_pos) as i32;
            let center = 10i32 - center_distance(new_pos) as i32;
            let momentum = (aft_my_t as i32 - cur_my_t as i32) - (aft_opp_t as i32 - cur_opp_t as i32);
            let (center_w, dist_w, mom_w) = if turn < 15 {
                (50, 0, 30)
            } else {
                (1, 2, 5)
            };

            let final_score = worst_voronoi * 1000
                + adj_penalty
                + open_nbrs * 10
                + dist * dist_w
                + center * center_w
                + momentum * mom_w;

            if final_score > best_score {
                best_score = final_score;
                best_dir = dir;
            }
        }

        best_dir
    }
}

fn voronoi_territory(
    grid: &Grid,
    my_start: GridPosition,
    opp_start: GridPosition,
    extra_blocked: &[GridPosition],
) -> (usize, usize) {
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

fn bfs_expand(
    grid: &Grid,
    queue: &mut VecDeque<GridPosition>,
    visited: &mut [bool; GRID_SIZE * GRID_SIZE],
) -> usize {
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

fn open_neighbor_count(grid: &Grid, pos: GridPosition) -> usize {
    pos.neighbors().filter(|n| n.is_empty(grid)).count()
}

fn center_distance(pos: GridPosition) -> u8 {
    let c = GRID_SIZE / 2;
    (pos.x() as i8 - c as i8).abs() as u8 + (pos.y() as i8 - c as i8).abs() as u8
}
