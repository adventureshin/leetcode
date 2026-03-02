use std::collections::HashMap;

pub struct Solution;

impl Solution {
    pub fn find_center(edges: Vec<Vec<i32>>) -> i32 {
        let edges_len = edges.len();
        let mut edge_map : HashMap<i32, i32> = HashMap::new();
        let mut center_node:i32 = 0;
        for edge in edges {
            for node in edge {
                *edge_map.entry(node).or_insert(0) += 1;
                if edge_map[&node] == edges_len as i32 {
                    center_node = node;
                }
            }
        }
        center_node
    }
}
