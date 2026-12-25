use std::collections::HashMap;

use serde::{Deserialize, Serialize};
use sha3::{Digest, Keccak256};

// [encodedPath, value]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Leaf {
  path: Vec<u8>,
  value: Vec<u8>,
}

// [hex1, hex2, ...hex16, value]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Branch {
  children: [Option<[u8; 32]>; 16],
  value: Vec<u8>,
}

// [encodedPath, childHash]
#[derive(Debug, Clone, Serialize, Deserialize)]
struct Extension {
  path: Vec<u8>,
  child: [u8; 32],
}

#[derive(Debug, Clone, Serialize, Deserialize)]
enum TrieNode {
  Leaf(Leaf),
  Branch(Branch),
  Extension(Extension),
}

pub trait Trie {
  fn insert(&mut self, key: Vec<u8>, value: Vec<u8>);
  fn get(&self, key: Vec<u8>) -> Option<Vec<u8>>;
  fn root_hash(&self) -> [u8; 32];
}

pub struct MerklePatriciaTrie {
  db: HashMap<[u8; 32], TrieNode>,
  root_node: Option<TrieNode>,
  root_hash: [u8; 32],
}

impl MerklePatriciaTrie {
  pub fn new() -> MerklePatriciaTrie {
    MerklePatriciaTrie {
      db: HashMap::new(),
      root_node: None,
      root_hash: [0u8; 32],
    }
  }
}

impl Trie for MerklePatriciaTrie {
  fn insert(&mut self, key: Vec<u8>, value: Vec<u8>) {
    let root_hash = add_to_trie(&mut self.db, self.root_node.clone(), key, value);

    self.root_hash = root_hash;
    self.root_node = self.db.get(&root_hash).cloned();
  }

  fn get(&self, key: Vec<u8>) -> Option<Vec<u8>> {
    if let Some(root_node) = self.root_node.clone() {
      let node = lookup_in_trie(&self.db, root_node, key);

      return match node {
        Some(TrieNode::Leaf(leaf)) => Some(leaf.value),
        Some(TrieNode::Branch(branch)) if branch.value.len() > 0 => Some(branch.value),
        _other => None,
      };
    }

    None
  }

  fn root_hash(&self) -> [u8; 32] {
    self.root_hash
  }
}

fn lookup_in_trie(
  db: &HashMap<[u8; 32], TrieNode>,
  node: TrieNode,
  key: Vec<u8>,
) -> Option<TrieNode> {
  match node {
    TrieNode::Leaf(leaf) => {
      if key.eq(&leaf.path) {
        return Some(TrieNode::Leaf(leaf));
      }

      return None;
    }
    TrieNode::Branch(branch) => {
      if key.is_empty() {
        return Some(TrieNode::Branch(branch));
      }

      if let Some(next_byte) = key.first() {
        if let Some(child_node_hash) = branch.children[*next_byte as usize] {
          if let Some(child_node) = db.get(&child_node_hash).cloned() {
            return lookup_in_trie(db, child_node, key[1..].to_vec());
          }
        }
      };

      return None;
    }
    TrieNode::Extension(extension) => {
      if key.is_empty() || !key.starts_with(&extension.path) {
        return None;
      }

      let match_len = extension
        .path
        .iter()
        .zip(&key)
        .take_while(|(x, y)| x == y)
        .count();

      if let Some(child_node) = db.get(&extension.child).cloned() {
        return lookup_in_trie(db, child_node, key[match_len..].to_vec());
      }

      return None;
    }
  }
}

fn add_to_trie(
  db: &mut HashMap<[u8; 32], TrieNode>,
  node: Option<TrieNode>,
  key: Vec<u8>,
  value: Vec<u8>,
) -> [u8; 32] {
  // Current node hash.
  let current_node_hash = node.as_ref().map_or([0u8; 32], keccak_trie_node);

  let updated_node = match node {
    None => {
      let leaf_node = TrieNode::Leaf(Leaf { path: key, value });
      let leaf_node_hash = keccak_trie_node(&leaf_node);
      db.insert(leaf_node_hash, leaf_node);

      return leaf_node_hash;
    }
    // Branch node cases.
    // 1. Move to the next child node.
    // 2. Create a leaf node with the remaining key bytes.
    Some(TrieNode::Branch(mut branch)) => {
      match key.first() {
        Some(next_byte) => {
          if let Some(child_hash) = branch.children[*next_byte as usize] {
            if let Some(child_node) = db.get(&child_hash).cloned() {
              let hash = add_to_trie(db, Some(child_node), key[1..].to_vec(), value);

              branch.children[*next_byte as usize] = Some(hash);
            }
          } else {
            let leaf_node = TrieNode::Leaf(Leaf {
              path: key[1..].to_vec(),
              value,
            });

            let node_hash = keccak_trie_node(&leaf_node);
            db.insert(node_hash, leaf_node);

            branch.children[*next_byte as usize] = Some(node_hash);
          };
        }
        None => {
          branch.value = value;
        }
      };

      TrieNode::Branch(branch)
    }
    // Extension node cases.
    // 1. Lead to the next node.
    // 2. If the path splits in the middle.
    // 2.a. Make a branch (contains new node's value) if the key to
    //      be added ends in the middle.
    // 2.b. Make a branch and a leaf (contains new node's value) if
    //      the key to be added has unmatched characters.
    // 2.c. After the split, if the right part has only one character,
    //      then point the character directly to extension.child. Else
    //      create another extension.
    // 2.d. After the split, if the left part has 0 characters,
    //      then replace the extension with the branch. Else point the
    //      extension to the branch.
    Some(TrieNode::Extension(mut extension)) => {
      let match_len = extension
        .path
        .iter()
        .zip(&key)
        .take_while(|(x, y)| x == y)
        .count();

      // 1. Lead to the next node.
      if key.starts_with(&extension.path) {
        if let Some(child_node) = db.get(&extension.child).cloned() {
          let hash = add_to_trie(db, Some(child_node), key[match_len..].to_vec(), value);
          extension.child = hash;
        }
      } else {
        // Split in the middle and add a branch.
        let (common_path, extension_rest_path) = extension.path.split_at(match_len);

        // Fully build branch node before adding to db to have the correct hash
        // of the node.
        let mut branch = Branch {
          children: [None; 16],
          // 2.a. Case when the key to be added ends in the middle and becomes
          // value in the branch.
          value: if match_len == key.len() {
            value.clone()
          } else {
            Vec::new()
          },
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

        // 2.c. Point to the current extension's child if the path after split
        // only has one character.
        if extension_rest_path.len() == 1 {
          branch.children[extension_rest_path[0] as usize] = Some(extension.child);
        } else {
          // 2.c. Else if the extension path after the split has more than one
          // character, then create a new extension pointing the current
          // extension's child.
          let extension_from_branch = TrieNode::Extension(Extension {
            // The first character of the path becomes a slot of the branch
            // below so it's not part of the node path.
            path: extension_rest_path[1..].to_vec(),
            child: extension.child,
          });
          let extension_from_branch_hash = keccak_trie_node(&extension_from_branch);
          db.insert(extension_from_branch_hash, extension_from_branch);
          // Point to the new extension that contains the current extension's
          // child.
          branch.children[extension_rest_path[0] as usize] = Some(extension_from_branch_hash);
        }

        // END Create a new extension branching out of the branch.

        // Point the old extension to the newly created branch.
        let branch_node = TrieNode::Branch(branch);
        let branch_node_hash = keccak_trie_node(&branch_node);
        db.insert(branch_node_hash, branch_node);

        // 2.d. If the left/common part of the split has any characters, then
        // point the existing extensing to the branch.
        if common_path.len() > 0 {
          extension.path = Vec::from(common_path);
          extension.child = branch_node_hash;
        } else {
          // 2.d. If the left/common part of the split has no characters, then
          // replace the extension with the branch.
          return branch_node_hash;
        }
      }

      TrieNode::Extension(extension)
    }
    // 1. If the key equals to the leaf path, then update the node's value.
    // 2. If the key differs from `leaf.path` or one of them ends before the other, split the path at the end of the common path and create a branch at the split.
    // 2.a. If the key ends at the split, the new value goes in the branch's value slot.
    // 2.b. If the key continues past the split, the new value goes in a new leaf under the branch. Its slot in the branch is the key's first nibble after the common part, and the new leaf's path is the rest of the key after that nibble.
    // 2.c. Old leaf's right part (the path after the split): its first nibble picks the branch slot which points to a leaf whose path is the rest of the right part after that nibble, holding the old value. Otherwise, if the right part is empty, the old value goes into the branch's value slot.
    // 2.d. Old leaf's left part (the common part): if it's empty, simply return the branch's hash. Otherwise, create an extension with the common part and point it to the branch.
    Some(TrieNode::Leaf(mut leaf)) => {
      // 1.
      if key.eq(&leaf.path) {
        leaf.value = value;

        TrieNode::Leaf(leaf)
      } else {
        let match_len = leaf
          .path
          .iter()
          .zip(&key)
          .take_while(|(x, y)| x == y)
          .count();

        let (common_path, leaf_rest_path) = leaf.path.split_at(match_len);

        // Create branch at the split.
        let mut branch = Branch {
          children: [None; 16],
          value: if match_len == leaf.path.len() {
            leaf.value.clone()
          } else if match_len == key.len() {
            value.clone()
          } else {
            Vec::new()
          },
        };

        // If the key continues after the split.
        if key.len() > match_len {
          let (_, new_leaf_path) = key.split_at(match_len);
          let new_leaf = TrieNode::Leaf(Leaf {
            path: new_leaf_path[1..].to_vec(),
            value: value.clone(),
          });
          let new_leaf_hash = keccak_trie_node(&new_leaf);
          db.insert(new_leaf_hash, new_leaf);

          branch.children[new_leaf_path[0] as usize] = Some(new_leaf_hash);
        }

        // 2.c. If the branch was created in the middle of the existing leaf path.
        if leaf_rest_path.len() > 0 {
          let leaf_node = TrieNode::Leaf(Leaf {
            path: leaf_rest_path[1..].to_vec(),
            value: leaf.value.clone(),
          });
          let leaf_node_hash = keccak_trie_node(&leaf_node);

          db.insert(leaf_node_hash, leaf_node);

          branch.children[leaf_rest_path[0] as usize] = Some(leaf_node_hash);
        }

        let branch_node = TrieNode::Branch(branch);
        let branch_node_hash = keccak_trie_node(&branch_node);

        db.insert(branch_node_hash, branch_node);

        // If there is no common path, then this leaf is replaced by the new branch.
        if common_path.len() == 0 {
          return branch_node_hash;
        } else {
          let extension_node = TrieNode::Extension(Extension {
            path: common_path.to_vec(),
            child: branch_node_hash,
          });
          let extension_node_hash = keccak_trie_node(&extension_node);

          db.insert(extension_node_hash, extension_node);

          return extension_node_hash;
        }
      }
    }
  };

  let updated_node_hash = keccak_trie_node(&updated_node);

  if current_node_hash != updated_node_hash {
    db.insert(updated_node_hash, updated_node);
  }

  return updated_node_hash;
}

fn keccak_trie_node(trie_node: &TrieNode) -> [u8; 32] {
  let serialized_node = postcard::to_stdvec(trie_node).unwrap();
  Keccak256::digest(serialized_node).into()
}
