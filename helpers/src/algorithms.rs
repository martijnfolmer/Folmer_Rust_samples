/// Computes the optimal row-to-column assignment using the Hungarian
/// (Kuhn-Munkres) algorithm for rectangular matrices with rows <= cols.
///
/// # Arguments
///
/// * costs - A row-major cost matrix of shape n x m where costs[i][j] is
///   the cost of assigning row i to column j, or None if disallowed.
///
/// # Returns
///
/// * Some(pairs) - A vector of (row, col) assignments of length n (empty
///   if costs is empty), with distinct columns.
/// * None - If m < n or every feasible assignment includes a None entry.
///
/// # Assumptions & Edge Cases
///
/// * **Rectangular shape:** All rows must have length m (ragged rows may
///   panic on indexing).
/// * **Negative costs:** Supported via i64 potentials.
/// * **Overflow caveats:** Large n can push n * 1_000_000_000_000 toward
///   i64::MAX inside the penalty calculation.
pub fn hungarian_assign_rows_to_cols(costs: &[Vec<Option<i32>>]) -> Option<Vec<(usize, usize)>> {
    let n = costs.len();
    if n == 0 {
        return Some(Vec::new());
    }
    let m = costs[0].len();
    if m < n {
        return None;
    }

    // Use a large penalty for unreachable paths so they are never picked if a valid path exists
    let inf: i64 = 1_000_000_000_000;

    // 1-indexed arrays required by standard Hungarian potentials
    let mut u = vec![0i64; n + 1];
    let mut v = vec![0i64; m + 1];
    let mut p = vec![0usize; m + 1];
    let mut way = vec![0usize; m + 1];

    for i in 1..=n {
        p[0] = i;
        let mut j0 = 0;
        let mut minv = vec![inf; m + 1];
        let mut used = vec![false; m + 1];

        loop {
            used[j0] = true;
            let i0 = p[j0];
            let mut delta = inf;
            let mut j1 = 0;

            for j in 1..=m {
                if !used[j] {
                    let cost = costs[i0 - 1][j - 1].map(|c| c as i64).unwrap_or(inf);
                    let cur = cost - u[i0] - v[j];
                    if cur < minv[j] {
                        minv[j] = cur;
                        way[j] = j0;
                    }
                    if minv[j] < delta {
                        delta = minv[j];
                        j1 = j;
                    }
                }
            }

            for j in 0..=m {
                if used[j] {
                    u[p[j]] += delta;
                    v[j] -= delta;
                } else {
                    minv[j] -= delta;
                }
            }

            j0 = j1;
            if p[j0] == 0 {
                break;
            }
        }

        loop {
            let j1 = way[j0];
            p[j0] = p[j1];
            j0 = j1;
            if j0 == 0 {
                break;
            }
        }
    }

    // Collect assignments and verify none was forced onto an unreachable (inf) edge
    let mut assignments = Vec::with_capacity(n);
    for j in 1..=m {
        if p[j] > 0 {
            let row = p[j] - 1;
            let col = j - 1;
            costs[row][col]?;
            assignments.push((row, col));
        }
    }

    Some(assignments)
}

/// Solves the rectangular linear sum assignment problem (Hungarian / Kuhn-Munkres
/// algorithm) for matrices with rows <= cols.
///
/// Finds the minimum total cost to assign every row (0.n) to a distinct
/// column (0.m), picking at most one entry per row and one per column.
///
/// # Arguments
///
/// * costs - A row-major cost matrix of shape n x m where costs[i][j] is
///   the cost of assigning row i to column j, or None if that assignment
///   is disallowed/unreachable.
///
/// # Returns
///
/// * Some(min_cost) - The minimum cumulative cost of a valid full assignment
///   (or 0 when costs is empty).
/// * None - If no valid assignment exists (for example, m < n or every
///   feasible matching is forced through at least one None entry).
///
/// # Assumptions & Edge Cases
///
/// * **Rectangular shape:** All rows must have the same length m (delegated to
///   [hungarian_assign_rows_to_cols]).
/// * **Empty input:** Returns Some(0) if costs.is_empty().
/// * **Negative costs:** Supported (potentials are accumulated in i64).
/// * **Unreachable edges (None):** Rejected by [hungarian_assign_rows_to_cols].
/// * **Overflow caveats:** total_cost as i32 truncates without checking if the
///   sum exceeds i32::MAX / i32::MIN.
///
/// # Complexity
///
/// * **Time:** $O(n^2 m)$
/// * **Space:** $O(n + m)$ auxiliary potential/matching arrays
///
/// # Example
///
/// 
/// let costs = vec![
///     vec![Some(4), Some(1), Some(3)],
///     vec![Some(2), Some(0), Some(5)],
/// ];
/// assert_eq!(min_cost_assignment(&costs), Some(3)); // (0, 2) + (1, 1) = 3 + 0
/// 
pub fn hungarian_min_cost_assignment(costs: &[Vec<Option<i32>>]) -> Option<i32> {
    let assignments = hungarian_assign_rows_to_cols(costs)?;
    let total_cost: i64 = assignments
        .into_iter()
        .map(|(row, col)| costs[row][col].unwrap() as i64)
        .sum();

    Some(total_cost as i32)
}