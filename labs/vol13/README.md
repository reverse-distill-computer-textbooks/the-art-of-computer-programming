# Runnable Volume 1 and Volume 3 labs

Both versions use the standard library. From the repository root:

```sh
python3 labs/vol13/labs.py
rustc --edition=2021 labs/vol13/labs.rs -o /tmp/knuth13-lab
/tmp/knuth13-lab
python3 -m unittest discover -s labs/vol13 -v
rustc --edition=2021 --test labs/vol13/labs.rs -o /tmp/knuth13-tests
/tmp/knuth13-tests
```

Pass one or more chapter numbers (1, 2, 5, 6) to either demo to run only those examples.

| Chapter | Model | Independent check |
| --- | --- | --- |
| 1 | Euclidean remainder trace | Library or exhaustive gcd check |
| 2 | Iterative arena tree traversal | Known asymmetric tree and empty root |
| 5 | Inversion count and stable merge | Quadratic pair count on every five-element ternary sequence; tagged duplicates |
| 6 | Lower bound and posting intersection | Library or sequential lower-bound check; intersecting and empty postings |

These are small executable teaching models, not performance benchmarks. Tree input must actually be a tree; posting lists are sorted and contain unique IDs.
