from itertools import combinations as choose, product
import unittest

from lab import color_count, combinations, exact_cover, gray, sat


class SearchTests(unittest.TestCase):
    def test_gray(self):
        for n in range(9):
            words = gray(n)
            self.assertEqual(sorted(words), list(range(1<<n)))
            self.assertTrue(all((a^b).bit_count() == 1 for a,b in zip(words,words[1:])))

    def test_combinations(self):
        for n in range(8):
            for k in range(n+2):
                self.assertEqual(combinations(n,k),list(choose(range(n),k)))

    def test_cover(self):
        rows = [3,5,2,12,8]
        candidates = (tuple(i for i,use in enumerate(s) if use) for s in product((False,True),repeat=len(rows)))
        want = {p for p in candidates if all(sum(bool(rows[i] & (1<<j)) for i in p) == 1 for j in range(4))}
        self.assertEqual(set(exact_cover(15,rows)),want)
        self.assertEqual(exact_cover(3,[1]),[])

    def test_sat(self):
        choices = [[1,2],[-1,2],[1,-2],[-1,-2],[1,1],[]]
        for selection in product((False,True),repeat=len(choices)):
            clauses = [c for c,use in zip(choices,selection) if use]
            def valid(s):
                return all(any(s[abs(l)-1] == (l > 0) for l in c) for c in clauses)
            witness = sat(2,clauses)
            self.assertEqual(witness is not None, any(valid(s) for s in product((False,True),repeat=2)))
            if witness is not None:
                self.assertTrue(valid(witness))

    def test_color(self):
        edges = [(0,1),(1,2),(0,2)]
        for selected in product((False,True),repeat=3):
            es = [e for e,use in zip(edges,selected) if use]
            for q in range(1,4):
                want = sum(all(a[i] != a[j] for i,j in es) for a in product(range(q),repeat=3))
                self.assertEqual(color_count(3,es,q),want)
