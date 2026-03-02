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
    fn check_unival(node: Option<Rc<RefCell<TreeNode>>>, is_unival: bool, init_val: i32) -> bool {
        if let Some(n) = node {
            let n = n.borrow();
            if is_unival && n.val == init_val {
                return Self::check_unival(n.left.clone(), true, init_val)
                    && Self::check_unival(n.right.clone(), true, init_val);
            }
            return false
        }
        true
    }
    pub fn is_unival_tree(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
        if let Some(n) = root {
            let n_borrowed = n.borrow();
            return Self::check_unival(Some(n.clone()), true, n_borrowed.val);
        }
        false
    }
}
