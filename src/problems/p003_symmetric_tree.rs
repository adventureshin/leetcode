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
    pub fn is_mirror(node_1: Option<Rc<RefCell<TreeNode>>>, node_2: Option<Rc<RefCell<TreeNode>>>) -> bool {
      match (node_1, node_2) {
        (None, None) => true,
        (Some(node_1), Some(node_2)) => {
          let node_1 = node_1.borrow();
          let node_2 = node_2.borrow();
          node_1.val == node_2.val && Self::is_mirror(node_1.left.clone(), node_2.right.clone()) && Self::is_mirror(node_1.right.clone(), node_2.left.clone())
        }
        _ => false,
      }
    }
    pub fn is_symmetric(root: Option<Rc<RefCell<TreeNode>>>) -> bool {
      let root_rc = root.unwrap();
      let root = root_rc.borrow();
      let node_1 = root.left.clone();
      let node_2 = root.right.clone();
      Self::is_mirror(node_1, node_2)
    }
}
