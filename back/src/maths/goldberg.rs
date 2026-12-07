use std::collections::{HashSet, VecDeque};

/// The 20 triangular faces of the icosahedron (matching your JS definition).
const ICO_FACES: [[u8; 3]; 20] = [
    [0, 11, 5],
    [0, 5, 1],
    [0, 1, 7],
    [0, 7, 10],
    [0, 10, 11],
    [1, 5, 9],
    [5, 11, 4],
    [11, 10, 2],
    [10, 7, 6],
    [7, 1, 8],
    [3, 9, 4],
    [3, 4, 2],
    [3, 2, 6],
    [3, 6, 8],
    [3, 8, 9],
    [4, 9, 5],
    [2, 4, 11],
    [6, 2, 10],
    [8, 6, 7],
    [9, 8, 1],
];

/// Returns all canonical `(face, u, v)` tiles within `radius` steps of `(face, u, v)`.
/// `n` is the subdivision frequency of the Class I Goldberg polyhedron (m = n).
pub fn get_tile_neighbors_in_radius(
    n: u32,
    face: u8,
    u: u32,
    v: u32,
    radius: u32,
) -> Vec<(u8, u32, u32)> {
    assert!(face < 20 && u + v <= n, "Invalid tile coordinates");

    let start = canonicalize(n, (face, u, v));
    let mut visited = HashSet::new();
    let mut queue = VecDeque::new();
    let mut results = Vec::new();

    visited.insert(start);
    queue.push_back((start, 0));

    while let Some((curr, dist)) = queue.pop_front() {
        results.push(curr);

        if dist < radius {
            for next in get_immediate_neighbors(n, curr) {
                let canon_next = canonicalize(n, next);
                if visited.insert(canon_next) {
                    queue.push_back((canon_next, dist + 1));
                }
            }
        }
    }

    results
}

/// Maps any tile (including shared edges and pentagon corners) to a unique
/// canonical `(face, u, v)` using the lowest face index.
fn canonicalize(n: u32, (face, u, v): (u8, u32, u32)) -> (u8, u32, u32) {
    let verts = ICO_FACES[face as usize];
    let w = n - u - v;

    // 1. Check if tile is one of the 12 pentagon corners
    let corner_vert = if u == 0 && v == 0 {
        Some(verts[0])
    } else if u == n && v == 0 {
        Some(verts[1])
    } else if u == 0 && v == n {
        Some(verts[2])
    } else {
        None
    };

    if let Some(target_v) = corner_vert {
        for (f_idx, f_verts) in ICO_FACES.iter().enumerate() {
            if let Some(pos) = f_verts.iter().position(|&x| x == target_v) {
                let coords = match pos {
                    0 => (0, 0),
                    1 => (n, 0),
                    _ => (0, n),
                };
                return (f_idx as u8, coords.0, coords.1);
            }
        }
    }

    // 2. Check if tile lies on an interior edge between two faces
    let edge = if v == 0 {
        Some((verts[0], verts[1], u)) // distance u from verts[0] toward verts[1]
    } else if u == 0 {
        Some((verts[0], verts[2], v)) // distance v from verts[0] toward verts[2]
    } else if w == 0 {
        Some((verts[1], verts[2], v)) // distance v from verts[1] toward verts[2]
    } else {
        None
    };

    if let Some((va, vb, dist_from_a)) = edge {
        if let Some((adj_face, adj_u, adj_v)) = map_edge_point(n, face, va, vb, dist_from_a) {
            if adj_face < face {
                return (adj_face, adj_u, adj_v);
            }
        }
    }

    (face, u, v)
}

/// Returns the 5 (for pentagons) or 6 (for hexagons) immediate neighbors of a tile.
fn get_immediate_neighbors(n: u32, (face, u, v): (u8, u32, u32)) -> Vec<(u8, u32, u32)> {
    // 6 standard axial hex directions on a triangle
    const DIRS: [(i32, i32); 6] = [(1, 0), (-1, 0), (0, 1), (0, -1), (1, -1), (-1, 1)];

    let mut neighbors = Vec::with_capacity(6);
    let mut seen = HashSet::with_capacity(6);
    let self_canon = canonicalize(n, (face, u, v));

    // If on a corner (pentagon), gather neighbors across all 5 incident faces
    let is_pentagon = (u == 0 && v == 0) || (u == n && v == 0) || (u == 0 && v == n);
    if is_pentagon {
        let verts = ICO_FACES[face as usize];
        let target_v = if u == 0 && v == 0 {
            verts[0]
        } else if u == n {
            verts[1]
        } else {
            verts[2]
        };

        for (f_idx, f_verts) in ICO_FACES.iter().enumerate() {
            if let Some(pos) = f_verts.iter().position(|&x| x == target_v) {
                let (cu, cv) = match pos {
                    0 => (0, 0),
                    1 => (n, 0),
                    _ => (0, n),
                };
                for &(du, dv) in &DIRS {
                    let nu = cu as i32 + du;
                    let nv = cv as i32 + dv;
                    if nu >= 0 && nv >= 0 && (nu + nv) as u32 <= n {
                        let cand = canonicalize(n, (f_idx as u8, nu as u32, nv as u32));
                        if cand != self_canon && seen.insert(cand) {
                            neighbors.push(cand);
                        }
                    }
                }
            }
        }
        return neighbors;
    }

    // Standard hexagon step (may cross at most one face edge)
    for &(du, dv) in &DIRS {
        let nu = u as i32 + du;
        let nv = v as i32 + dv;
        let nw = n as i32 - nu - nv;

        let step = if nu >= 0 && nv >= 0 && nw >= 0 {
            Some((face, nu as u32, nv as u32))
        } else {
            step_across_edge(n, face, u, v, nu, nv, nw)
        };

        if let Some(raw_tile) = step {
            let cand = canonicalize(n, raw_tile);
            if cand != self_canon && seen.insert(cand) {
                neighbors.push(cand);
            }
        }
    }

    neighbors
}

/// Handles a single step that crosses one of the 3 edges of `face`.
fn step_across_edge(
    n: u32,
    face: u8,
    u: u32,
    v: u32,
    nu: i32,
    nv: i32,
    nw: i32,
) -> Option<(u8, u32, u32)> {
    let verts = ICO_FACES[face as usize];
    let ni = n as i32;

    // Determine which edge was crossed and project onto the adjacent face
    if nv < 0 {
        // Crossed V0-V1 edge (v == 0). Adjacent face shares (V0, V1) in reverse winding (V1, V0).
        let (adj_face, _) = find_adjacent_face(face, verts[0], verts[1])?;
        // Stepping out by 1 unit in -v corresponds to stepping 1 unit inward on adj_face.
        // In barycentric coords, moving across V0-V1 shifts u along the edge:
        let edge_u = (u as i32 + nv).clamp(0, ni) as u32;
        step_inward_from_edge(n, adj_face, verts[0], verts[1], edge_u, (-nv) as u32)
    } else if nu < 0 {
        // Crossed V0-V2 edge (u == 0).
        let (adj_face, _) = find_adjacent_face(face, verts[0], verts[2])?;
        let edge_v = (v as i32 + nu).clamp(0, ni) as u32;
        step_inward_from_edge(n, adj_face, verts[0], verts[2], edge_v, (-nu) as u32)
    } else if nw < 0 {
        // Crossed V1-V2 edge (u + v == n).
        let (adj_face, _) = find_adjacent_face(face, verts[1], verts[2])?;
        let edge_v = (v as i32).clamp(0, ni) as u32;
        step_inward_from_edge(n, adj_face, verts[1], verts[2], edge_v, (-nw) as u32)
    } else {
        None
    }
}

/// Finds the unique neighboring face sharing directed edge `(va, vb)`.
fn find_adjacent_face(face: u8, va: u8, vb: u8) -> Option<(u8, [u8; 3])> {
    for (f_idx, &f_verts) in ICO_FACES.iter().enumerate() {
        if f_idx as u8 != face && f_verts.contains(&va) && f_verts.contains(&vb) {
            return Some((f_idx as u8, f_verts));
        }
    }
    None
}

/// Maps a point on shared edge `(va, vb)` at `dist_from_a` to `(adj_face, u, v)`.
fn map_edge_point(n: u32, face: u8, va: u8, vb: u8, dist_from_a: u32) -> Option<(u8, u32, u32)> {
    step_inward_from_edge(
        n,
        find_adjacent_face(face, va, vb)?.0,
        va,
        vb,
        dist_from_a,
        0,
    )
}

/// Places a point on `adj_face` at `dist_from_a` along `(va, vb)` and `inward` steps into the face.
fn step_inward_from_edge(
    n: u32,
    adj_face: u8,
    va: u8,
    vb: u8,
    dist_from_a: u32,
    inward: u32,
) -> Option<(u8, u32, u32)> {
    let f_verts = ICO_FACES[adj_face as usize];
    let pos_a = f_verts.iter().position(|&x| x == va)?;
    let pos_b = f_verts.iter().position(|&x| x == vb)?;
    let pos_c = 3 - pos_a - pos_b; // The opposite vertex of adj_face

    let mut bary = [0u32; 3];
    bary[pos_c] = inward;
    bary[pos_a] = n - dist_from_a - inward;
    bary[pos_b] = dist_from_a;

    // bary = [w, u, v] where bary[0] is V0, bary[1] is V1, bary[2] is V2
    Some((adj_face, bary[1], bary[2]))
}
