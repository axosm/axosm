import * as THREE from 'three';

// Standard normalized icosahedron vertices
const PHI = (1 + Math.sqrt(5)) / 2;
const ICO_VERTICES: THREE.Vector3[] = [
  new THREE.Vector3(-1,  PHI,  0).normalize(),
  new THREE.Vector3( 1,  PHI,  0).normalize(),
  new THREE.Vector3(-1, -PHI,  0).normalize(),
  new THREE.Vector3( 1, -PHI,  0).normalize(),
  new THREE.Vector3( 0, -1,  PHI).normalize(),
  new THREE.Vector3( 0,  1,  PHI).normalize(),
  new THREE.Vector3( 0, -1, -PHI).normalize(),
  new THREE.Vector3( 0,  1, -PHI).normalize(),
  new THREE.Vector3( PHI,  0, -1).normalize(),
  new THREE.Vector3( PHI,  0,  1).normalize(),
  new THREE.Vector3(-PHI,  0, -1).normalize(),
  new THREE.Vector3(-PHI,  0,  1).normalize(),
];

// The 20 triangular faces of an icosahedron (indices to ICO_VERTICES)
const ICO_FACES: [number, number, number][] = [
  [0, 11, 5],  [0, 5, 1],   [0, 1, 7],   [0, 7, 10],  [0, 10, 11],
  [1, 5, 9],   [5, 11, 4],  [11, 10, 2], [10, 7, 6],  [7, 1, 8],
  [3, 9, 4],   [3, 4, 2],   [3, 2, 6],   [3, 6, 8],   [3, 8, 9],
  [4, 9, 5],   [2, 4, 11],  [6, 2, 10],  [8, 6, 7],   [9, 8, 1]
];

interface PrimalTriangle {
  dualCenterUnit: THREE.Vector3;
}

interface GoldbergGraph {
  subdivision: number;
  primalVerticesUnit: THREE.Vector3[];
  gridToPrimalVertex: Map<string, number>;
  vertexToTriangles: number[][];
  triangles: PrimalTriangle[];
}

const graphCache = new Map<number, GoldbergGraph>();

function quantizeKey(v: THREE.Vector3): string {
  const scale = 1e6;
  return `${Math.round(v.x * scale)},${Math.round(v.y * scale)},${Math.round(v.z * scale)}`;
}

function clampGridCoords(u: number, v: number, subdivision: number): [number, number] {
  const n = Math.max(1, Math.floor(subdivision));
  let cu = Math.max(0, Math.min(n, Math.round(u)));
  let cv = Math.max(0, Math.min(n, Math.round(v)));
  if (cu + cv > n) {
    const excess = cu + cv - n;
    if (cu >= cv) {
      cu = Math.max(0, cu - excess);
    } else {
      cv = Math.max(0, cv - excess);
    }
  }
  return [cu, cv];
}

function buildGoldbergGraph(subdivision: number): GoldbergGraph {
  const n = Math.max(1, Math.floor(subdivision));
  const cached = graphCache.get(n);
  if (cached) return cached;

  const primalVerticesUnit: THREE.Vector3[] = [];
  const posToIndex = new Map<string, number>();
  const gridToPrimalVertex = new Map<string, number>();
  const vertexToTriangles: number[][] = [];
  const triangles: PrimalTriangle[] = [];

  const getOrCreateVertex = (dir: THREE.Vector3): number => {
    const unit = dir.clone().normalize();
    const key = quantizeKey(unit);
    const existing = posToIndex.get(key);
    if (existing !== undefined) return existing;

    const idx = primalVerticesUnit.length;
    primalVerticesUnit.push(unit);
    posToIndex.set(key, idx);
    vertexToTriangles.push([]);
    return idx;
  };

  for (let face = 0; face < ICO_FACES.length; face++) {
    const [i0, i1, i2] = ICO_FACES[face];
    const a = ICO_VERTICES[i0];
    const b = ICO_VERTICES[i1];
    const c = ICO_VERTICES[i2];

    const faceGrid: number[][] = [];

    for (let u = 0; u <= n; u++) {
      const row: number[] = [];
      for (let v = 0; v <= n - u; v++) {
        const w1 = u / n;
        const w2 = v / n;
        const w0 = Math.max(0, 1 - w1 - w2);

        const p = new THREE.Vector3()
          .addScaledVector(a, w0)
          .addScaledVector(b, w1)
          .addScaledVector(c, w2)
          .normalize();

        const vIdx = getOrCreateVertex(p);
        row.push(vIdx);
        gridToPrimalVertex.set(`${face}:${u}:${v}`, vIdx);
      }
      faceGrid.push(row);
    }

    for (let u = 0; u < n; u++) {
      for (let v = 0; v < n - u; v++) {
        const p00 = faceGrid[u][v];
        const p10 = faceGrid[u + 1][v];
        const p01 = faceGrid[u][v + 1];

        const addTri = (ia: number, ib: number, ic: number) => {
          const triIdx = triangles.length;
          const centroidUnit = new THREE.Vector3()
            .add(primalVerticesUnit[ia])
            .add(primalVerticesUnit[ib])
            .add(primalVerticesUnit[ic])
            .normalize();

          triangles.push({ dualCenterUnit: centroidUnit });
          vertexToTriangles[ia].push(triIdx);
          vertexToTriangles[ib].push(triIdx);
          vertexToTriangles[ic].push(triIdx);
        };

        addTri(p00, p10, p01);

        if (u + v + 1 < n) {
          const p11 = faceGrid[u + 1][v + 1];
          addTri(p10, p11, p01);
        }
      }
    }
  }

  const graph: GoldbergGraph = {
    subdivision: n,
    primalVerticesUnit,
    gridToPrimalVertex,
    vertexToTriangles,
    triangles,
  };
  graphCache.set(n, graph);
  return graph;
}

function getPrimalVertexIndex(graph: GoldbergGraph, face: number, u: number, v: number): number {
  const [cu, cv] = clampGridCoords(u, v, graph.subdivision);
  const direct = graph.gridToPrimalVertex.get(`${face}:${cu}:${cv}`);
  if (direct !== undefined) return direct;

  const [i0, i1, i2] = ICO_FACES[face];
  const w1 = cu / graph.subdivision;
  const w2 = cv / graph.subdivision;
  const w0 = Math.max(0, 1 - w1 - w2);
  const target = new THREE.Vector3()
    .addScaledVector(ICO_VERTICES[i0], w0)
    .addScaledVector(ICO_VERTICES[i1], w1)
    .addScaledVector(ICO_VERTICES[i2], w2)
    .normalize();

  let bestIdx = 0;
  let bestDot = -Infinity;
  for (let i = 0; i < graph.primalVerticesUnit.length; i++) {
    const d = graph.primalVerticesUnit[i].dot(target);
    if (d > bestDot) {
      bestDot = d;
      bestIdx = i;
    }
  }
  return bestIdx;
}

/**
 * Calculates the 3D surface position for a unit on a Goldberg sphere.
 * @param face Face index (0 to 19)
 * @param u Local U coordinate on the face grid
 * @param v Local V coordinate on the face grid
 * @param subdivision Grid resolution N along each face edge
 * @param radius Planet radius in world units
 */
export function getTileCenter(
  face: number,
  u: number,
  v: number,
  subdivision: number,
  radius: number
): THREE.Vector3 {
  const graph = buildGoldbergGraph(subdivision);
  const vIdx = getPrimalVertexIndex(graph, face, u, v);
  return graph.primalVerticesUnit[vIdx].clone().multiplyScalar(radius);
}

/**
 * Checks if a grid coordinate represents one of the 12 pentagon centers.
 */
export function isPentagonTile(u: number, v: number, subdivision: number): boolean {
  const [cu, cv] = clampGridCoords(u, v, subdivision);
  return (
    (cu === 0 && cv === 0) ||
    (cu === subdivision && cv === 0) ||
    (cu === 0 && cv === subdivision)
  );
}

/**
 * Generates boundary 3D vertices for a single Goldberg tile on the sphere surface.
 */
export function getTileVertices(
  face: number,
  u: number,
  v: number,
  subdivision: number,
  radius: number
): THREE.Vector3[] {
  const graph = buildGoldbergGraph(subdivision);
  const vIdx = getPrimalVertexIndex(graph, face, u, v);
  const centerUnit = graph.primalVerticesUnit[vIdx];
  const incidentTris = graph.vertexToTriangles[vIdx];

  const refUp = Math.abs(centerUnit.y) > 0.99 ? new THREE.Vector3(1, 0, 0) : new THREE.Vector3(0, 1, 0);
  const tangentX = new THREE.Vector3().crossVectors(refUp, centerUnit).normalize();
  const tangentY = new THREE.Vector3().crossVectors(centerUnit, tangentX).normalize();

  const sortedDuals = incidentTris
    .map((triIdx) => {
      const dualUnit = graph.triangles[triIdx].dualCenterUnit;
      const rel = dualUnit.clone().sub(centerUnit);
      const angle = Math.atan2(rel.dot(tangentY), rel.dot(tangentX));
      return { dualUnit, angle };
    })
    .sort((a, b) => a.angle - b.angle);

  return sortedDuals.map((item) => item.dualUnit.clone().multiplyScalar(radius));
}
