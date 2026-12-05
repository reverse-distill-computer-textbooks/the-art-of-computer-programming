# Chapter 7 paired labs

These are small, deterministic models, not reproductions of Knuth's implementations. Both programs print the same examples. Tests compare search answers to brute-force witnesses, generated combinations to independent enumerators, and Gray order to a permutation/transition specification. No dependencies beyond Python 3.10+ and Rust 1.85+.

- Gray and combinations materialize small outputs. Limit Gray words to fewer than 32 bits for Rust, and much less for practical memory use. Combinations generate increasing, zero-based index tuples and include one empty choice when k=0.
- Exact cover uses unsigned bit masks within 64 columns. All columns are required, rows are nonempty, and solutions distinguish different row indices even if their masks agree. This level copies or trails row choices but does not implement the sparse dancing-links structure.
- SAT uses signed, 1-based CNF literal indices, with no zero literals. The function returns one witness or no witness. It uses unit propagation and chronological branching, not learned clauses or proof logging.
- CSP enumerates all labelled colorings of a small undirected graph using binary inequality, propagation, and a minimum-domain choice. Vertices are zero-based and Rust accepts up to 63 colors; counts must fit the machine integer. Color relabelings are different assignments.

[4A](https://www.informit.com/store/art-of-computer-programming-volume-4a-combinatorial-9780201038040) · [4B](https://www.informit.com/store/art-of-computer-programming-volume-4b-combinatorial-9780137926794) · [Fascicle 7 contents](https://www.informit.com/articles/article.aspx?p=3222331&seqNum=2)
