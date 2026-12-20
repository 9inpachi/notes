# Merkle Patricia Trie

- https://ethereum.org/developers/docs/data-structures-and-encoding/patricia-merkle-trie/
- https://medium.com/codechain/modified-merkle-patricia-trie-how-ethereum-saves-a-state-e6d7555078dd

This is a special form of Trie data structure that Ethereum uses to store and cryptographically verify all of its key-value data. This includes accounts state, contract storage, transactions and receipts (in a block).

As a start, this is how a Radix Trie works with Ethereum requirements. This trie is then extended into Merkle Patricia Trie.

- Each node has 17 slots and is an array.
  - The first 16 slots are hexadecimal numbers which are 4 bits nibbles (0, 1, 2, 3, 4, 5, 6, 7, 8, 9, A, B, C, D, E, F) while the last slot is the value at that node. 4 bits (0s and 1s) make up 16 possible combinations which are hex characters (0 to F).
  - `[i_1, i_2, ...i_n, value]`
- There is a separate flat structure `db` that stores each full node based on a hashed key. `db.lookup` can be used to fetch a node of the trie.
- Each slot in the array stores a hash and not a hex nibble.
- When starting lookup at root node, the first hex character tells us which slot of the node/array to look at for the hash of the next node. For example, for `6F`, we will go to the 7th slot of the array and get the hash there.
  - This hash will then be used in `db.lookup(hash)` to get the next trie node.
- Once we have the next node, the second hex character will tell us which slot of the node/array to look at for the hash. For 6F, we will go to the 16th slot for `F`. This will give us the hash at the slot again and we will do `db.lookup(hash2)` to get the next node which will contain the value for the key `6F`.

```
Root node  =  db.lookup(rootHash)
  0   1   2   3   4   5   6   7   8   9   A   B   C   D   E   F  val
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+
|   |   |   |   |   |   |h1 |   |   |   |   |   |   |   |   |   |   |
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+
                          |   key[0] = '6'  ->  slot 6 holds hash h1
                          |
                          |   db.lookup(h1)
                          |
                          v
Node '6'  =  db.lookup(h1)
  0   1   2   3   4   5   6   7   8   9   A   B   C   D   E   F  val
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+
|   |   |   |   |   |   |   |   |   |   |   |   |   |   |   |h2 |   |
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+
                                                              |
                                                              |   key[1] = 'F'
                                                              |   slot F holds h2
                                                              |   db.lookup(h2)
                                                              v
Node '6F'  =  db.lookup(h2)
  0   1   2   3   4   5   6   7   8   9   A   B   C   D   E   F  val
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+
|   |   |   |   |   |   |   |   |   |   |   |   |   |   |   |   |cat|
+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+---+

No nibbles left: slot 16 (value) = "cat"   ->   get("6F") = "cat"
```

## Types of Nodes in a Merkle Patricia Trie

The trie has 4 kinds of nodes.

1. `Null`: (represented as empty string).
2. `Branch`: A full node with 17 slots array with first 16 possible hex and 17th the value `[h1, ...h16, value]`.
3. `Leaf`: The terminal node which contains the path and value `[encodedPath, value]`.
4. `Extension`: An extended path where multiple characters long path don't have a leaf/branch in between `[encodedPath, key]`.
