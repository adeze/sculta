use sculta_core::scene::Scene;
use sculta_lang::{eval_script, Dialect};
use std::{
    ffi::{c_char, CString},
    fmt::Write,
    panic::catch_unwind,
    slice, str,
};

// Encode names outside the USD identifier grammar, reserving the prefix for injectivity.
fn identifier(name: &str) -> String {
    if name.starts_with("encoded_")
        || name.is_empty()
        || name.as_bytes()[0].is_ascii_digit()
        || !name.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'_')
    {
        format!(
            "encoded_{}",
            name.bytes().map(|b| format!("{b:02x}")).collect::<String>()
        )
    } else {
        name.to_owned()
    }
}

fn usda(source: &str) -> Result<String, String> {
    let mut scene = Scene::new();
    scene.strict_manifold = true;
    scene.allow_fs_import = false;
    eval_script(&mut scene, Dialect::Pipe, source)?;
    let scale = scene.unit.meters_per_unit();
    let mut out = String::from("#usda 1.0\n(\n defaultPrim = \"Model\"\n metersPerUnit = 1\n upAxis = \"Y\"\n)\ndef Xform \"Model\" {\n");
    let mut nodes = scene.placed_nodes().peekable();
    if nodes.peek().is_none() {
        return Err("The model contains no visible parts.".into());
    }
    for node in nodes {
        let name = identifier(node.name);
        let mesh = node.world_mesh();
        let editable = name == node.name && scene.get_part(node.name).is_ok();
        writeln!(
            out,
            "def Mesh \"{name}\" (\n prepend apiSchemas = [\"MaterialBindingAPI\"]"
        )
        .unwrap();
        if editable {
            writeln!(out, " customData = {{\n dictionary apple = {{ bool spatialEditable = 1 }}\n string scultaPart = \"{name}\"\n double scultaMetersPerUnit = {scale}\n }}").unwrap();
        }
        out.push_str(") {\n uniform token subdivisionScheme = \"none\"\n");
        if editable {
            out.push_str(" double3 xformOp:translate = (0, 0, 0)\n uniform token[] xformOpOrder = [\"xformOp:translate\"]\n");
        }
        out.push_str(" point3f[] points = [");
        for (i, p) in mesh.verts.iter().enumerate() {
            if i != 0 {
                out.push(',');
            }
            write!(out, "({}, {}, {})", p.x * scale, p.z * scale, -p.y * scale).unwrap();
        }
        out.push_str("]\n");
        let mut counts = Vec::new();
        let mut indices = Vec::new();
        let mut subsets = std::collections::BTreeMap::<u16, Vec<usize>>::new();
        let (corner_normals, offsets) = mesh.compute_corner_normals_flat();
        out.push_str(" normal3f[] normals = [");
        for (i, face) in mesh.faces.iter().enumerate() {
            for triangle in mesh.triangulate_face_corners(i) {
                subsets.entry(face.mat_id).or_default().push(counts.len());
                counts.push(3);
                for corner in triangle {
                    if !indices.is_empty() {
                        out.push(',');
                    }
                    indices.push(face.verts[corner]);
                    let normal = corner_normals[offsets[i] + corner];
                    write!(out, "({}, {}, {})", normal.x, normal.z, -normal.y).unwrap();
                }
            }
        }
        writeln!(
            out,
            "] (interpolation = \"faceVarying\")\n int[] faceVertexCounts = {counts:?}\n int[] faceVertexIndices = {indices:?}"
        )
        .unwrap();
        let single_material = subsets.len() == 1;
        for (id, faces) in subsets {
            let Some(mat) = mesh.materials.get(id as usize) else {
                continue;
            };
            let [r, g, b, a] = sculta_core::export::srgb_rgba_to_linear(mat.color);
            let path = format!("/Model/{name}/Mat{id}");
            writeln!(out, " def Material \"Mat{id}\" {{\n token outputs:surface.connect = <{path}/Shader.outputs:surface>\n def Shader \"Shader\" {{\n uniform token info:id = \"UsdPreviewSurface\"\n color3f inputs:diffuseColor = ({r}, {g}, {b})\n float inputs:opacity = {a}\n float inputs:roughness = {}\n float inputs:metallic = {}\n token outputs:surface\n }}\n }}",mat.roughness,mat.metallic).unwrap();
            if single_material {
                writeln!(out, " rel material:binding = <{path}>").unwrap();
                continue;
            }
            writeln!(out, " def GeomSubset \"Faces{id}\" (prepend apiSchemas = [\"MaterialBindingAPI\"]) {{\n uniform token elementType = \"face\"\n uniform token familyName = \"materialBind\"\n int[] indices = {faces:?}\n rel material:binding = <{path}>\n }}").unwrap();
        }
        out.push_str("}\n");
    }
    out.push_str("}\n");
    Ok(out)
}

/// # Safety
/// The caller provides length readable bytes and writable storage for one result pointer.
#[no_mangle]
pub unsafe extern "C" fn sculta_usda(
    input: *const u8,
    len: usize,
    result: *mut *mut c_char,
) -> bool {
    if result.is_null() || input.is_null() {
        return false;
    }
    let value = catch_unwind(|| {
        let bytes = unsafe { slice::from_raw_parts(input, len) };
        usda(str::from_utf8(bytes).map_err(|e| e.to_string())?)
    })
    .unwrap_or_else(|_| Err("Sculta evaluation failed internally.".into()));
    let ok = value.is_ok();
    let text = value.unwrap_or_else(|error| error);
    unsafe {
        *result = CString::new(text.replace('\0', "�")).unwrap().into_raw();
    }
    ok
}

/// # Safety
/// Free only a result from sculta_usda, exactly once.
#[no_mangle]
pub unsafe extern "C" fn sculta_string_free(value: *mut c_char) {
    if !value.is_null() {
        drop(unsafe { CString::from_raw(value) });
    }
}
