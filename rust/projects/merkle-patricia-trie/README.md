# Merkle Patricia Trie

An implementation of the Ethereum Merkle Patricia Trie.

## Branch Node Cases

1. If the key is not empty and branch.children[next_char] has value, then move along the trie.
2. If the key is not empty and branch.children[next_char] has no value, then create a leaf node for the key with the path.
3. If the key is empty, then update the branch's value.

## Extension Node Cases

1. If the key starts with `extension.path` (including when it equals it), recurse into `extension.child` with the rest of the key, then update `extension.child` to the returned hash. The child is always a branch, so the branch case handles the rest. If the key equals the path, the rest is empty and the value goes in that branch's value slot.
2. If the key differs from `extension.path` or ends partway along it, split the path at the end of the common part and create a branch there.
   1. If the key ends at the split, the new value goes in the branch's value slot.
   2. If the key differs from the path at the split, the new value goes in a new leaf under the branch. Its slot is the key's first nibble after the common part, and its path is the rest of the key after that nibble.
   3. Old extension's right part (the path after the split): its first nibble picks the branch slot. If nothing is left after that nibble, the slot points directly to `extension.child`. Otherwise, the slot points to a new extension whose path is the rest of the right part, pointing to `extension.child`.
   4. Old extension's left part (the common part): if it's empty, the branch replaces the extension, so return the branch's hash. Otherwise, shorten the extension's path to the common part and point it to the branch.

## Leaf Node Cases

1. If the key equals to the leaf path, then update the node's value.
2. If the key differs from `leaf.path` or one of them ends before the other, split the path at the end of the common path and create a branch at the split.
   1. If the key ends at the split, the new value goes in the branch's value slot.
   2. If the key continues past the split, the new value goes in a new leaf under the branch. Its slot in the branch is the key's first nibble after the common part, and the new leaf's path is the rest of the key after that nibble.
   3. Old leaf's right part (the path after the split): its first nibble picks the branch slot which points to a leaf whose path is the rest of the right part after that nibble, holding the old value. Otherwise, if the right part is empty, the old value goes into the branch's value slot.
   4. Old leaf's left part (the common part): if it's empty, simply return the branch's hash. Otherwise, create an extension with the common part and point it to the branch.
