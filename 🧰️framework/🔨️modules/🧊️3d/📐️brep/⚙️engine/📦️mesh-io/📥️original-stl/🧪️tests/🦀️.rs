use super::*;
use semio_framework_value::AuthoringWallet;

fn base64(bytes: &[u8]) -> String {
    const ALPHABET: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::new();
    for chunk in bytes.chunks(3) {
        let n = (u32::from(chunk[0]) << 16) | (u32::from(*chunk.get(1).unwrap_or(&0)) << 8) | u32::from(*chunk.get(2).unwrap_or(&0));
        result.push(ALPHABET[((n >> 18) & 63) as usize] as char);
        result.push(ALPHABET[((n >> 12) & 63) as usize] as char);
        result.push(if chunk.len() > 1 { ALPHABET[((n >> 6) & 63) as usize] as char } else { char::from(61) });
        result.push(if chunk.len() > 2 { ALPHABET[(n & 63) as usize] as char } else { char::from(61) });
    }
    result
}

#[test]
fn retained_stl_preserves_prefixed_ascii_and_binary_geometry() {
    let rows: serde_json::Value = serde_json::from_str(include_str!("../../🧪️tests/🔬️unit/🔣️stl-prefix.json")).unwrap();
    let expected = vec![Pnt3::new(0.0, 0.0, 0.0), Pnt3::new(2.0, 0.0, 0.0), Pnt3::new(0.0, 3.0, 0.0)];
    for row in rows.as_array().unwrap() {
        let prefix: Vec<u8> = row["prefixHex"].as_str().unwrap().as_bytes().chunks_exact(2).map(|pair| u8::from_str_radix(std::str::from_utf8(pair).unwrap(), 16).unwrap()).collect();
        let encoding = row["encoding"].as_str().unwrap();
        let bytes = if encoding == "binary" {
            let mut bytes = export_stl(&TriangleMesh { positions: expected.clone(), normals: vec![Vec3::Z; 3], indices: vec![0, 1, 2] }).unwrap();
            bytes[..prefix.len()].copy_from_slice(&prefix);
            bytes
        } else {
            let mut bytes = prefix;
            bytes.extend_from_slice(if encoding == "ascii-upper" { b"SOLID test\n" } else { b"solid test\n" });
            bytes.extend_from_slice(b"facet normal 0 0 1\nouter loop\nvertex 0 0 0\nvertex 2 0 0\nvertex 0 3 0\nendloop\nendfacet\nendsolid test\n");
            bytes
        };
        let source = base64(&bytes);
        let mut decoder = StlDecode::new(&source, 0.01).unwrap();
        for _ in 0..10000 {
            if decoder.ready() { break; }
            let demand = decoder.demand();
            let grant = RetainedCloneGrant { maximum_items: 1, maximum_copy_bytes: demand.copy_bytes, maximum_capacity_bytes: demand.capacity_bytes, maximum_release_bytes: demand.release_bytes, maximum_depth: demand.depth };
            let mut wallet = AuthoringWallet::new(grant, 1);
            let turn = wallet.run_invoked(grant, 1, |effect| {
                let mut effect = effect.reborrow(grant, 1).unwrap();
                decoder.step(&source, &mut effect)
            }).unwrap().unwrap();
            turn.output.unwrap();
        }
        assert!(decoder.ready(), "{}", row["id"]);
        assert_eq!(decoder.mesh.positions, expected, "{}", row["id"]);
        assert_eq!(decoder.mesh.indices, [0, 1, 2], "{}", row["id"]);
    }
}
