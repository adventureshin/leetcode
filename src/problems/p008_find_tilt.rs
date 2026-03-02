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
            right: None
        }
    }
}

use std::rc::Rc;
use std::cell::RefCell;
pub struct Solution;

impl Solution {
    fn dfs(node:Option<Rc<RefCell<TreeNode>>>, total_tilt: &mut i32) -> i32 {
        if let Some(n) = node {
            let n = n.borrow();
            let left_sum = Self::dfs(n.left.clone(), total_tilt);
            let right_sum = Self::dfs(n.right.clone(), total_tilt);
            *total_tilt += (left_sum - right_sum).abs();
            return n.val + left_sum + right_sum
        }
        0
    }
    pub fn find_tilt(root: Option<Rc<RefCell<TreeNode>>>) -> i32 {
        let mut total_tilt:i32 = 0;
        Self::dfs(root, &mut total_tilt);
        total_tilt
    }
}
