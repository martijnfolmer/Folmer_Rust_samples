#![allow(dead_code)] // Usefull for not getting warnings for not using certain helper functions

/// Everything to do with pathfinding, so A*, breadth first, grids, etc.
use std::collections::{HashMap, HashSet, VecDeque};

/// Done:
/// find all node distances from a starting node
/// forward propagation find path length
/// breadth first search using node graphs
/// find all characters belonging to a certain char in a grid

///Todo :
/// node graph search using costs
/// a star pathfinding
/// a star with costs
/// grids a star (return path coordinates)

/// Calculates the distances from one node in a node graph to every other node it can reach
/// returns a hashmap with the node names it can reach as keys, and the travelled distance it
/// took to reach it
///
/// The node graph needs to be bidirectional, so 'node name' : 'hashset of all node names it is connected to'
///
/// NOTE : this does not take cost into account, assuming each edge has the same cost
pub fn node_distance_node_graph<'a>(
    node_graph: &HashMap<&'a str, HashSet<&'a str>>,
    start: &'a str,
) -> HashMap<&'a str, u64> {
    let mut distances: HashMap<&str, u64> = HashMap::new();
    distances.insert(start, 0);

    if node_graph.is_empty() || !node_graph.contains_key(start) {
        return distances;
    }

    let mut queue: VecDeque<&str> = VecDeque::from([start]);

    while let Some(current_node) = queue.pop_front() {
        let next_distance = distances[current_node] + 1;

        if let Some(neighbors) = node_graph.get(current_node) {
            for &neighbor in neighbors {
                if !distances.contains_key(neighbor) {
                    distances.insert(neighbor, next_distance);
                    queue.push_back(neighbor);
                }
            }
        }
    }

    distances
}

/// Finds a shortest unweighted path from _start to _end in _node_graph using
/// breadth-first search (BFS).
///
/// Returns a vector of node labels representing the path with the fewest edges,
/// or an empty vector if no path exists or if either _start or _end_ is missing
/// from _node_graph.
pub fn bfs_node_graph<'a>(
    _node_graph: &HashMap<&'a str, HashSet<&'a str>>,
    _start: &'a str,
    _end: &'a str,
) -> Vec<&'a str> {
    // Check if start and end are actually in the node graph
    if !_node_graph.contains_key(_start) || !_node_graph.contains_key(_end) {
        return Vec::new();
    }

    // if start and end are the same location, the path is simple
    if _start == _end {
        return vec![_start];
    }

    let mut queue: VecDeque<(&'a str, Vec<&'a str>)> = VecDeque::new();
    queue.push_back((_start, vec![_start]));

    let mut visited: HashSet<&'a str> = HashSet::from([_start]);

    while let Some((current_node, path)) = queue.pop_front() {
        if let Some(neighbors) = _node_graph.get(current_node) {
            for &neighbor in neighbors {
                if neighbor == _end {
                    let mut result = path;
                    result.push(neighbor);
                    return result;
                }

                if visited.insert(neighbor) {
                    let mut next_path = path.clone();
                    next_path.push(neighbor);
                    queue.push_back((neighbor, next_path));
                }
            }
        }
    }

    Vec::new()
}

/// Maps each node in a rectangular grid graph (with N, E, S, W connections) to
/// an (x, y) coordinate pair. We use grid coordinates. The node graph must be bidirectional,
/// so 'node name' : 'hashset of node names that it is connected to'
///
/// Corners are identified as nodes with exactly 2 neighbors. An arbitrary corner
/// becomes (0, 0), its nearest corner becomes (width, 0), and every other
/// node's coordinates are derived from its distances to those two corners
pub fn node_graph_to_grid_coordinates<'a>(
    node_graph: &HashMap<&'a str, HashSet<&'a str>>,
) -> HashMap<&'a str, (u64, u64)> {
    // Choose a corner node (nodes with 2 neighbors)
    let all_corners: Vec<&'a str> = node_graph
        .iter()
        .filter_map(|(&key, value)| (value.len() == 2).then_some(key))
        .collect();

    // First corner becomes (0, 0) (arbitrary, rotations/mirroring checked later)
    let first_corner: &str = all_corners[0];
    let dist_from_corner: HashMap<&str, u64> = node_distance_node_graph(node_graph, first_corner);

    // Adjacent corner (closest other corner to first_corner)
    let adjacent_corner: &str = *all_corners[1..]
        .iter()
        .min_by_key(|&&c| dist_from_corner[c])
        .expect("grid must have at least two corners"); // this really shouldn't happen if we have a normal grid
    let dist_adjacent_corner: HashMap<&str, u64> =
        node_distance_node_graph(node_graph, adjacent_corner);

    // Width of the grid
    let width = dist_from_corner[adjacent_corner];

    // Compute (x, y) coordinates for every node
    let mut all_coordinates: HashMap<&'a str, (u64, u64)> = HashMap::new();
    for &node in node_graph.keys() {
        let d0 = dist_from_corner[node];
        let d1 = dist_adjacent_corner[node];
        let x = (d0 + width - d1) / 2;
        let y = (d0 + d1 - width) / 2;
        all_coordinates.insert(node, (x, y));
    }

    all_coordinates
}

/// Grids
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)] // so we can do things like add to hashset and compare
pub struct Coord(usize, usize);

/// Get the locations of a certain character in a grid of characters
pub fn get_all_char_grid(grid: &Vec<Vec<char>>, character_to_find: char) -> Vec<Coord> {
    let mut all_coor: Vec<Coord> = Vec::new();
    let height = grid.len();
    let width = grid[0].len();

    for xco in 0..width {
        for yco in 0..height {
            if grid[yco][xco] == character_to_find {
                all_coor.push(Coord(xco, yco))
            }
        }
    }

    all_coor
}

/// Get the locations of all characters in a characters_to_find that are inside of grid
pub fn get_all_chars_grid(grid: &Vec<Vec<char>>, characters_to_find: Vec<char>) -> Vec<Coord> {
    let mut all_coor: Vec<Coord> = Vec::new();
    let height = grid.len();
    let width = grid[0].len();

    for xco in 0..width {
        for yco in 0..height {
            if characters_to_find.contains(&grid[yco][xco]) {
                all_coor.push(Coord(xco, yco))
            }
        }
    }

    all_coor
}

/// Find how many steps it takes in a grid to go from start_loc to end_loc, using forward propagation
/// unweighted, so the first one we find will get there
pub fn path_distance_grid(
    grid: &Vec<Vec<char>>,
    start_loc: Coord,
    end_loc: Coord,
    wall_char: char,
) -> Option<i32> {
    if start_loc == end_loc {
        return Some(0);
    }

    let height = grid.len() as i32;
    let width = grid[0].len() as i32;

    let directions: [(i32, i32); 4] = [(1, 0), (0, -1), (-1, 0), (0, 1)];

    let mut visited: HashSet<Coord> = HashSet::new();
    visited.insert(start_loc);

    // Store ((x, y), current_steps) in the queue
    let mut queue: VecDeque<(Coord, i32)> = VecDeque::new();
    queue.push_back((start_loc, 0));

    while let Some((Coord(x, y), steps)) = queue.pop_front() {
        for (dx, dy) in directions {
            let nx = x as i32 + dx;
            let ny = y as i32 + dy;

            // Check grid boundaries
            if nx >= 0 && nx < width && ny >= 0 && ny < height {
                let next_coord = Coord(nx as usize, ny as usize);

                // Check if we reached the target
                if next_coord == end_loc {
                    return Some(steps + 1);
                }

                // Check for walls ('#') and whether we already visited this cell
                if grid[next_coord.1][next_coord.0] != wall_char && !visited.contains(&next_coord) {
                    visited.insert(next_coord);
                    queue.push_back((next_coord, steps + 1));
                }
            }
        }
    }

    None // Return None if target is completely blocked off
}
