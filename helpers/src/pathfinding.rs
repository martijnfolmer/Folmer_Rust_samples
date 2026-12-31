#![allow(dead_code)] // Usefull for not getting warnings for not using certain helper functions


/// Everything to do with pathfinding, so A*, breadth first, grids, etc.

use std::collections::{HashSet, HashMap, VecDeque};

/// Done:
/// find all node distances from a starting node

///Todo :
/// breadth first search using node graphs
/// node graph search using costs
/// a star pathfinding
/// a star with costs
/// grids a star

/// Calculates the distances from one node in a node graph to every other node it can reach
/// returns a hashmap with the node names it can reach as keys, and the travelled distance it
/// took to reach it
///
/// The node graph needs to be bidirectional, so 'node name' : 'hashset of all node names it is connected to'
///
/// NOTE : this does not take cost into account, assuming each edge has the same cost
pub fn node_distance_node_graph<'a>(node_graph: &HashMap<&'a str, HashSet<&'a str>>, start: &'a str, ) -> HashMap<&'a str, u64>{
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
pub fn bfs_node_graph<'a>(_node_graph: &HashMap<&'a str, HashSet<&'a str>>, _start: &'a str, _end: &'a str) -> Vec<&'a str> {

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

