// Definition for a binary tree node.
#[derive(Debug, PartialEq, Eq)]
pub struct TreeNode {
    pub val: i32,
    pub left: Option<Rc<RefCell<TreeNode>>>,
    pub right: Option<Rc<RefCell<TreeNode>>>,
}

impl TreeNode {
    #[inline]
    pub fn new(val: i32) -> Self {
        TreeNode {
            val,
            left: None,
            right: None,
        }
    }
}

use std::cell::RefCell;
use std::char::MAX;
use std::rc::Rc;

pub struct Solution;

impl Solution {
    fn make_paths(path: String, node: Rc<RefCell<TreeNode>>) -> Vec<String> {
        let n = node.borrow();
        let new_path = format!("{}->{}", path, n.val.clone());
        let left_node = n.left.clone();
        let right_node = n.right.clone();
        let mut path_vec: Vec<String> = Vec::new();
        if left_node.is_none() && right_node.is_none() {
            return vec![new_path];
        }
        if !left_node.is_none() {
            path_vec.extend(Self::make_paths(new_path.clone(), left_node.unwrap()));
        }
        if !right_node.is_none() {
            path_vec.extend(Self::make_paths(new_path, right_node.unwrap()));
        }
        path_vec
    }
    pub fn binary_tree_paths(root: Option<Rc<RefCell<TreeNode>>>) -> Vec<String> {
        let mut init_vec: Vec<String> = Vec::new();
        match root {
            None => init_vec,
            Some(node) => {
                let n = node.borrow();
                let mut init_path = n.val.clone().to_string();
                let left_node = n.left.clone();
                let right_node = n.right.clone();
                if left_node.is_none() && right_node.is_none() {
                    return vec![init_path];
                }
                if !left_node.is_none() {
                    init_vec.extend(Self::make_paths(init_path.clone(), n.left.clone().unwrap()));
                }
                if !right_node.is_none() {
                    init_vec.extend(Self::make_paths(init_path, n.right.clone().unwrap()));
                }
                init_vec
            }
        }
    }
}
