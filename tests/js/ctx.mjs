import * as THREE from 'three';

export function ctxStub(world) {
    return {
        blinkers: [],
        flat: (color, o = {}) => new THREE.MeshStandardMaterial({ color, ...o }),
        emissive: (color) => new THREE.MeshStandardMaterial({ color }),
        add: (geo, mat, x, y, z, parent = world) => {
            const mesh = new THREE.Mesh(geo, mat);
            mesh.position.set(x, y, z);
            mesh.castShadow = mesh.receiveShadow = true;
            parent.add(mesh);
            return mesh;
        },
    };
}
