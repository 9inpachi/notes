use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sha3::{Digest, Keccak256};

// [encodedPath, value]
#[derive(Clone, Serialize, Deserialize)]
struct Leaf {
  path: Vec<u8>,
  value: Vec<u8>,
}

// [hex1, hex2, ...hex16, value]
#[derive(Clone, Serialize, Deserialize)]
struct Branch {
  children: [Option<[u8; 32]>; 16],
  value: Vec<u8>,
}

// [encodedPath, childHash]
#[derive(Clone, Serialize, Deserialize)]
struct Extension {
  path: Vec<u8>,
  child: [u8; 32],
}

#[derive(Clone, Serialize, Deserialize)]
enum TrieNode {
  Leaf(Leaf),
  Branch(Branch),
  Extension(Extension),
}

fn main() {
  let db: HashMap<[u8; 32], TrieNode> = HashMap::new();

  let rootBranch = Branch {
    children: [Option::None; 16],
    value: vec![],
  };
  let rootNode = TrieNode::Branch(rootBranch);
}

fn add_to_trie(db: &mut HashMap<[u8; 32], TrieNode>, node: TrieNode, key: Vec<u8>, value: Vec<u8>) {
  // Return if there is no next byte (key is empty).
  let Some(next_byte) = key.first() else {
    return;
  };

  match node {
    // Branch node cases.
    // 1. Move to the next child node.
    // 2. Create a leaf node with the remaining key bytes.
    TrieNode::Branch(mut branch) => {
      if let Some(child_hash) = branch.children[*next_byte as usize] {
        if let Some(child_node) = db.get(&child_hash).cloned() {
          return add_to_trie(db, child_node, key[1..].to_vec(), value);
        }
      } else {
        let leaf_node = TrieNode::Leaf(Leaf {
          path: key.clone(),
          value,
        });

        let node_hash = keccak_trie_node(&leaf_node);
        db.insert(node_hash, leaf_node);

        branch.children[*next_byte as usize] = Some(node_hash);
      };
    }
    // Extension node cases.
    // 1. Lead to the next node.
    // 2. If the path splits in the middle.
    // 2.a. Make a branch (contains new node's value) if the key to
    //      be added ends in the middle.
    // 2.b. Make a branch and a leaf (contains new node's value) if
    //      the key to be added has unmatched characters.
    TrieNode::Extension(mut extension) => {
      let match_len = extension
        .path
        .iter()
        .zip(&key)
        .take_while(|(x, y)| x == y)
        .count();

      // 1. Lead to the next node.
      if key.starts_with(&extension.path) {
        if let Some(child_node) = db.get(&extension.child).cloned() {
          return add_to_trie(db, child_node, key[match_len..].to_vec(), value);
        }

        // TODO: Will there ever be an else case?

        return;
      }

      // 2. If the path splits in the middle.
      if match_len > 0 {
        // Split in the middle and add a branch.
        let (before_path, after_path_existing) = extension.path.split_at(match_len);

        // 2.a. Case when the key to be added ends in the middle and becomes
        // value in the branch.
        let branch_value = if match_len == key.len() {
          value.clone()
        } else {
          Vec::new()
        };

        // Fully build branch node before adding to db to have the correct hash
        // of the node.
        let mut branch = Branch {
          children: [Option::None; 16],
          value: branch_value,
        };

        // 2.b. Case when the key to be added becomes a leaf branching out of
        // the branch.
        if key.len() > match_len {
          let (_, leaf_path) = key.split_at(match_len);
          let leaf_node = TrieNode::Leaf(Leaf {
            // The first character of the path becomes a slot of the branch
            // below so it's not part of the node path.
            path: leaf_path[1..].to_vec(),
            value: value.clone(),
          });
          let leaf_node_hash = keccak_trie_node(&leaf_node);
          db.insert(leaf_node_hash, leaf_node);

          branch.children[leaf_path[0] as usize] = Some(leaf_node_hash);
        }

        // Create a new extension branching out of the branch.
        let extension_from_branch = TrieNode::Extension(Extension {
          // The first character of the path becomes a slot of the branch
          // below so it's not part of the node path.
          path: after_path_existing[1..].to_vec(),
          child: extension.child,
        });
        let extension_from_branch_hash = keccak_trie_node(&extension_from_branch);
        db.insert(extension_from_branch_hash, extension_from_branch);
        // Point to the old (long) extension's child.
        branch.children[after_path_existing[0] as usize] = Some(extension.child);

        // Point the old extension to the newly created branch.
        let branch_node = TrieNode::Branch(branch);
        let branch_node_hash = keccak_trie_node(&branch_node);
        db.insert(branch_node_hash, branch_node);

        extension.path = Vec::from(before_path);
        extension.child = branch_node_hash;
      }

      // 1. End of case 2 (2.a. and 2.b.).
    }
    // Leaf node cases.
    // 1. The leaf path splits in the middle.
    // 1.a. Create an extension and a branch with two leaves (one old and one new) if
    //      the key to be added has unmatched characters.
    // 1.b. Create an extension and a branch (with value of the new node)
    //      if the key to be added ends in the middle.
    // 2. The new node's key is longer than the leaf.
    // 2.a. Create an extension and a branch (with value of current node)
    //      and a new leaf branching out of the new branch.
    // 3. The key equals the leaf path: replace the value.
    TrieNode::Leaf(leaf) => {}
  }
}

fn keccak_trie_node(trie_node: &TrieNode) -> [u8; 32] {
  let serialized_node = postcard::to_stdvec(trie_node).unwrap();
  Keccak256::digest(serialized_node).into()
}
