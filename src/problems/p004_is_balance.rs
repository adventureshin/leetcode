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
  fn height(node: Option<Rc<RefCell<TreeNode>>>) -> i32 {
    match node {
      None => 0,
      Some(node) => {
        let node = node.borrow();
        let left_height = Self::height(node.left.clone());
        let right_height = Self::height(node.right.clone());
        if left_height == -1 || right_height == -1 || (left_height - right_height).abs() > 1 {
          return -1
        };
        1 + left_height.max(right_height)
      }
    }
  }
  pub fn is_balanced(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
    Self::height(root) != -1
  }
}
