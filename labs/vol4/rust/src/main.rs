fn gray(n: u32) -> Vec<u32> {
    (0..(1 << n)).map(|i| i ^ (i >> 1)).collect()
}

fn combinations(n: usize, k: usize) -> Vec<Vec<usize>> {
    if k > n {
        return vec![];
    }
    let mut output = vec![];
    let mut state: Vec<_> = (0..k).collect();
    loop {
        output.push(state.clone());
        let Some(i) = (0..k).rev().find(|&i| state[i] < n - k + i) else {
            return output;
        };
        state[i] += 1;
        for j in i + 1..k {
            state[j] = state[j - 1] + 1;
        }
    }
}

fn exact_cover(columns: u64, rows: &[u64]) -> Vec<Vec<usize>> {
    assert!(rows.iter().all(|&r| r != 0 && r & !columns == 0));
    fn search(uncovered: u64, rows: &[u64], trail: &mut Vec<usize>, output: &mut Vec<Vec<usize>>) {
        if uncovered == 0 {
            let mut indices = trail.clone();
            indices.sort_unstable();
            output.push(indices);
            return;
        }
        let first = uncovered & uncovered.wrapping_neg();
        for (i, &row) in rows.iter().enumerate() {
            if row & first != 0 && row & uncovered == row {
                trail.push(i);
                search(uncovered ^ row, rows, trail, output);
                trail.pop();
            }
        }
    }
    let mut out = vec![];
    search(columns, rows, &mut vec![], &mut out);
    out
}

fn sat(variables: usize, clauses: &[Vec<i32>]) -> Option<Vec<bool>> {
    let mut clauses = clauses.to_vec();
    for c in &mut clauses {
        c.sort_unstable();
        c.dedup();
        assert!(c
            .iter()
            .all(|&l| (1..=variables).contains(&(l.unsigned_abs() as usize))));
    }
    fn search(mut state: Vec<Option<bool>>, clauses: &[Vec<i32>]) -> Option<Vec<bool>> {
        loop {
            let mut forced = None;
            'clause: for clause in clauses {
                let mut open = 0;
                let mut last = 0;
                for &l in clause {
                    match state[l.unsigned_abs() as usize - 1] {
                        Some(value) if value == (l > 0) => continue 'clause,
                        None => {
                            open += 1;
                            last = l;
                        }
                        _ => (),
                    }
                }
                match open {
                    0 => return None,
                    1 => {
                        forced = Some(last);
                        break;
                    }
                    _ => (),
                }
            }
            let Some(l) = forced else {
                break;
            };
            state[l.unsigned_abs() as usize - 1] = Some(l > 0);
        }
        if let Some(i) = state.iter().position(Option::is_none) {
            for value in [false, true] {
                let mut child = state.clone();
                child[i] = Some(value);
                if let Some(model) = search(child, clauses) {
                    return Some(model);
                }
            }
            None
        } else {
            state.into_iter().collect()
        }
    }
    search(vec![None; variables], &clauses)
}

fn color_count(vertices: usize, edges: &[(usize, usize)], colors: u32) -> usize {
    assert!(colors < 64);
    if edges.iter().any(|&(u, v)| u == v) {
        return 0;
    }
    fn search(mut domains: Vec<u64>, edges: &[(usize, usize)]) -> usize {
        loop {
            let mut changed = false;
            for &(u, v) in edges {
                for (a, b) in [(u, v), (v, u)] {
                    if domains[a].count_ones() == 1 && domains[a] & domains[b] != 0 {
                        domains[b] &= !domains[a];
                        changed = true;
                    }
                }
            }
            if domains.contains(&0) {
                return 0;
            }
            if !changed {
                break;
            }
        }
        let Some((i, mut d)) = domains
            .iter()
            .copied()
            .enumerate()
            .filter(|&(_, d)| d.count_ones() > 1)
            .min_by_key(|&(_, d)| d.count_ones())
        else {
            return 1;
        };
        let mut total = 0;
        while d != 0 {
            let c = d & d.wrapping_neg();
            d ^= c;
            let mut child = domains.clone();
            child[i] = c;
            total += search(child, edges);
        }
        total
    }
    search(vec![(1 << colors) - 1; vertices], edges)
}

fn main() {
    let words = gray(4);
    assert!(words.windows(2).all(|w| (w[0] ^ w[1]).count_ones() == 1));
    println!(
        "gray {}",
        words
            .iter()
            .collect::<std::collections::BTreeSet<_>>()
            .len()
    );
    println!("combinations {}", combinations(5, 3).len());
    println!("exact-cover {}", exact_cover(15, &[3, 5, 2, 12, 8]).len());
    let mut clauses = vec![vec![1, 2], vec![-1, 3], vec![-2]];
    let model: String = sat(3, &clauses)
        .unwrap()
        .into_iter()
        .map(|b| if b { '1' } else { '0' })
        .collect();
    println!("sat {model}");
    clauses.push(vec![-3]);
    assert!(sat(3, &clauses).is_none());
    println!("unsat yes");
    let edges = [(0, 1), (1, 2), (0, 2)];
    println!(
        "colorings {} {}",
        color_count(3, &edges, 2),
        color_count(3, &edges, 3)
    );
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::collections::BTreeSet;

    #[test]
    fn all_gray_words() {
        for n in 0..9 {
            let words = gray(n);
            assert_eq!(
                words.iter().copied().collect::<BTreeSet<_>>(),
                (0..1 << n).collect()
            );
            assert!(words.windows(2).all(|w| (w[0] ^ w[1]).count_ones() == 1));
        }
    }

    #[test]
    fn combinations_match_masks() {
        for n in 0..8 {
            for k in 0..=n {
                let want: BTreeSet<_> = (0..1usize << n)
                    .filter(|i| i.count_ones() as usize == k)
                    .collect();
                let got = combinations(n, k);
                assert_eq!(got.len(), want.len());
                assert_eq!(
                    got.into_iter()
                        .map(|v| v.into_iter().map(|i| 1usize << i).sum())
                        .collect::<BTreeSet<_>>(),
                    want
                );
            }
        }
    }

    #[test]
    fn cover_matches_subsets() {
        let rows = [3, 5, 2, 12, 8];
        let want: BTreeSet<_> = (0..1 << rows.len())
            .filter_map(|m| {
                let selected: Vec<_> = (0..rows.len()).filter(|&i| m & (1 << i) != 0).collect();
                (0..4)
                    .all(|b| {
                        selected
                            .iter()
                            .filter(|&&i| rows[i] & (1 << b) != 0)
                            .count()
                            == 1
                    })
                    .then_some(selected)
            })
            .collect();
        assert_eq!(
            exact_cover(15, &rows).into_iter().collect::<BTreeSet<_>>(),
            want
        );
        assert!(exact_cover(3, &[1]).is_empty());
    }

    #[test]
    fn sat_matches_truth_table() {
        let choices = [
            vec![1, 2],
            vec![-1, 2],
            vec![1, -2],
            vec![-1, -2],
            vec![1, 1],
            vec![],
        ];
        for mask in 0..1 << choices.len() {
            let cs: Vec<_> = choices
                .iter()
                .enumerate()
                .filter(|&(i, _)| mask & (1 << i) != 0)
                .map(|(_, c)| c.clone())
                .collect();
            let valid = |s: &[bool]| {
                cs.iter().all(|c| {
                    c.iter()
                        .any(|&l: &i32| s[l.unsigned_abs() as usize - 1] == (l > 0))
                })
            };
            let oracle = [false, true]
                .iter()
                .any(|&a| [false, true].iter().any(|&b| valid(&[a, b])));
            let got = sat(2, &cs);
            assert_eq!(got.is_some(), oracle);
            if let Some(witness) = got {
                assert!(valid(&witness));
            }
        }
    }

    #[test]
    fn count_all_three_vertex_graphs() {
        let all = [(0, 1), (1, 2), (0, 2)];
        for mask in 0..8 {
            let es: Vec<_> = all
                .into_iter()
                .enumerate()
                .filter(|&(i, _)| mask & (1 << i) != 0)
                .map(|(_, e)| e)
                .collect();
            for q in 1..4 {
                let mut want = 0;
                for a in 0..q {
                    for b in 0..q {
                        for c in 0..q {
                            let t = [a, b, c];
                            if es.iter().all(|&(i, j)| t[i] != t[j]) {
                                want += 1;
                            }
                        }
                    }
                }
                assert_eq!(color_count(3, &es, q), want);
            }
        }
    }
}
