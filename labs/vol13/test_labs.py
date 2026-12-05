from bisect import bisect_left
from itertools import product
from math import gcd
from unittest import TestCase

from labs import gcd_trace, inorder, intersection, inv_count, lower_bound, stable_merge


class Models(TestCase):
    def test_gcd(self):
        for a,b in product(range(30),repeat=2):
            self.assertEqual(gcd_trace(a,b)[0],gcd(a,b))

    def test_inorder(self):
        nodes = [(2,None,1),(5,2,None),(4,None,None)]
        self.assertEqual(inorder(nodes,0),[2,4,5])
        self.assertEqual(inorder(nodes,None),[])

    def test_sort(self):
        for xs in product(range(3), repeat=5):
            pairs = sum(x>y for i,x in enumerate(xs) for y in xs[i+1:])
            self.assertEqual(inv_count(xs),(sorted(xs),pairs))
        self.assertEqual(stable_merge([(1,'A'),(1,'B')], [(1,'C')]), [(1,'A'),(1,'B'),(1,'C')])

    def test_search(self):
        for xs,k in product(([],[2,4,4,9],[0,0,0]),range(-1,11)):
            self.assertEqual(lower_bound(xs,k),bisect_left(xs,k))
        self.assertEqual(intersection([2,5,7,9],[5,6,9]),[5,9])
        self.assertEqual(intersection([], [0,2]),[])
