use merkle_patricia_trie::{MerklePatriciaTrie, Trie};

fn main() {
  let mut merkle_trie = MerklePatriciaTrie::new();

  merkle_trie.insert(&[1, 12, 3], String::from("Hello 1").into_bytes());
  println!("root_hash={:?}", merkle_trie.root_hash());
  merkle_trie.insert(&[1, 2, 5], String::from("Hello 2").into_bytes());
  println!("root_hash={:?}", merkle_trie.root_hash());
  merkle_trie.insert(&[2, 10, 3], String::from("Hello 3").into_bytes());
  println!("root_hash={:?}", merkle_trie.root_hash());

  let val1 = merkle_trie.get(&[1, 12, 3]);
  print_string(val1);
  let val2 = merkle_trie.get(&[1, 2, 5]);
  print_string(val2);
  let val3 = merkle_trie.get(&[2, 10, 3]);
  print_string(val3);
}

fn print_string(bytes: Option<&[u8]>) {
  println!("value={}", str::from_utf8(bytes.unwrap()).unwrap());
}
