import math
import unittest
from labs.vol2.lab import egcd, horner, lcg_period, limbs, mul, permutations_from_paths, residue_counts, truncated_mul, unit_series_inverse

class Seminumerical(unittest.TestCase):
    def test_modulo_preimages(self):
        self.assertEqual(lcg_period(5,1,16,0),16)
        self.assertEqual(lcg_period(2,0,16,1),1)
        self.assertEqual(residue_counts(16,6,False),[3,3,3,3,2,2])
        for m in range(1,64):
            for k in range(1,m+1):
                self.assertEqual(residue_counts(m,k,True),[m//k]*k)

    def test_permutation_paths(self):
        for n in range(6):
            self.assertEqual(len(permutations_from_paths(n)), math.factorial(n))

    def test_limb_product(self):
        for base in [2,3,10,100,65536,2**32-1]:
            for a in [0,1,77,99999,2**32-2]:
                for b in [0,1,77,99999,2**32-2]:
                    self.assertEqual(mul(limbs(a,base),limbs(b,base),base),limbs(a*b,base))

    def test_identities(self):
        for a in range(32):
            for b in range(32):
                g,x,y=egcd(a,b)
                self.assertEqual(g,math.gcd(a,b))
                self.assertEqual(x*a+y*b,g)
        a=[1,4,2,7,9]
        for n in range(1,17):
            self.assertEqual(truncated_mul(a,unit_series_inverse(a,n,13),n,13),[1]+[0]*(n-1))
        self.assertEqual(horner([5,-1,0,2],3),56)
