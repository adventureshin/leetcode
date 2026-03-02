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
use std::char::MAX;

pub struct Solution;

impl Solution {
  pub fn invert_tree(root: Option<Rc<RefCell<TreeNode>>>) -> Option<Rc<RefCell<TreeNode>>> {
    match root {
      None => return root,
      Some(node) => {
        let mut n = node.borrow_mut();
        let left_node = n.left.clone();
        let right_node = n.right.clone();
        n.left = right_node;
        n.right = left_node;
        Self::invert_tree(n.left.clone());
        Self::invert_tree(n.right.clone());
        drop(n);
        Some(node)
      }
    }
  }
}
