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

