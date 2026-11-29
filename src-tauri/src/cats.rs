use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatSpot {
    /// "head" | "body" | "leftArm" | "rightArm"
    pub part: String,
    /// Normalized offset (-1..1 for head/body; 0..1 along arm from shoulder to paw)
    pub x: f64,
    /// Normalized vertical offset (-1..1 for head/body; lateral px for arm)
    pub y: f64,
    pub rx: f64,
    pub ry: f64,
    #[serde(default)]
    pub rotation: f64,
    pub color: String,
    #[serde(default = "default_opacity")]
    pub opacity: f64,
}

fn default_opacity() -> f64 {
    0.85
}

fn default_skin_kind() -> String {
    "params".to_string()
}

fn default_fur_color() -> String {
    "#ffffff".to_string()
}

fn default_image_width() -> u32 {
    224
}

fn default_image_height() -> u32 {
    278
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatImageBox {
    /// Normalized 0..1 source-image coordinates.
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatImagePoint {
    /// Normalized 0..1 source-image coordinates.
    pub x: f32,
    pub y: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatImageSkin {
    /// Stored filename inside <app_data>/cat-images/<cat-id>/
    pub idle: String,
    #[serde(default)]
    pub blink: Option<String>,
    #[serde(default)]
    pub shy: Option<String>,
    #[serde(default)]
    pub happy: Option<String>,
    #[serde(default)]
    pub angry: Option<String>,
    #[serde(default)]
    pub curious: Option<String>,
    #[serde(default)]
    pub head_box: Option<CatImageBox>,
    #[serde(default)]
    pub left_paw_box: Option<CatImageBox>,
    #[serde(default)]
    pub right_paw_box: Option<CatImageBox>,
    #[serde(default)]
    pub tail_anchor: Option<CatImagePoint>,
    /// Species hint: cat | dog | rabbit | bird | fish | other. Never force-cat.
    #[serde(default)]
    pub pet_type: Option<String>,
    /// Animation profile: cat | dog | generic | none.
    #[serde(default)]
    pub motion_profile: Option<String>,
    /// Tail overlay: cat | wag | none | image.
    #[serde(default)]
    pub tail_mode: Option<String>,
    /// Paw overlay: vector | crop | none.
    #[serde(default)]
    pub paw_mode: Option<String>,
    #[serde(default = "default_image_width")]
    pub width: u32,
    #[serde(default = "default_image_height")]
    pub height: u32,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct CatSkinConfig {
    pub id: String,
    pub name: String,
    #[serde(default)]
    pub emoji: Option<String>,
    #[serde(default)]
    pub builtin: bool,

    /// "params" (default) or "image"
    #[serde(default = "default_skin_kind")]
    pub kind: String,
    /// Image skin asset manifest; only used when kind == "image"
    #[serde(default)]
    pub image_skin: Option<CatImageSkin>,

    // Core fur & outline
    #[serde(default = "default_fur_color")]
    pub fur_color: String,
    #[serde(default)]
    pub fur_secondary_color: Option<String>,
    #[serde(default)]
    pub outline_color: Option<String>,
    #[serde(default)]
    pub leg_line_color: Option<String>,

    // Pattern preset: "solid" | "bicolor" | "tuxedo" | "tabby" | "calico" | "siamese"
    #[serde(default)]
    pub pattern: Option<String>,
    #[serde(default)]
    pub mask_color: Option<String>,
    #[serde(default)]
    pub forehead_bridge_color: Option<String>,
    #[serde(default)]
    pub flank_color: Option<String>,
    #[serde(default)]
    pub belly_bib_color: Option<String>,
    #[serde(default)]
    pub stripe_color: Option<String>,
    #[serde(default)]
    pub calico_patch_color: Option<String>,

    // Ears
    #[serde(default)]
    pub ear_outer_color: Option<String>,
    #[serde(default)]
    pub ear_tip_color: Option<String>,
    #[serde(default)]
    pub ear_inner_color: Option<String>,
    #[serde(default)]
    pub ear_tuft_color: Option<String>,

    // Tail
    #[serde(default)]
    pub tail_color: Option<String>,
    #[serde(default)]
    pub tail_tip_color: Option<String>,
    #[serde(default)]
    pub tail_fluffy: Option<bool>,
    #[serde(default)]
    pub tail_stripes: Option<bool>,

    // Eyes & face
    #[serde(default = "default_eye_top")]
    pub eye_color_top: String,
    #[serde(default)]
    pub eye_color_bottom: Option<String>,
    #[serde(default)]
    pub pupil_color: Option<String>,
    #[serde(default)]
    pub eye_catchlight: Option<bool>,
    #[serde(default)]
    pub eye_rim_color: Option<String>,
    #[serde(default)]
    pub squint_color: Option<String>,
    #[serde(default)]
    pub squint_glow_color: Option<String>,
    #[serde(default)]
    pub nose_color: Option<String>,
    #[serde(default)]
    pub mouth_color: Option<String>,
    #[serde(default)]
    pub blush_color: Option<String>,
    #[serde(default)]
    pub whisker_color: Option<String>,

    // Arms & paws
    #[serde(default)]
    pub arm_color: Option<String>,
    #[serde(default)]
    pub paw_color: Option<String>,
    #[serde(default)]
    pub paw_outline_color: Option<String>,
    #[serde(default)]
    pub arm_crease_color: Option<String>,

    // Keyboard & mouse accent theme
    #[serde(default)]
    pub accent_color: Option<String>,
    #[serde(default)]
    pub accent_side_color: Option<String>,

    // Upstream v5.1.3+ contour and full facial sculpting (params cats only)
    #[serde(default)]
    pub face_shape: Option<String>,
    #[serde(default)]
    pub head_width: Option<f64>,
    #[serde(default)]
    pub jaw_squareness: Option<f64>,
    #[serde(default)]
    pub ear_shape: Option<String>,
    #[serde(default)]
    pub ear_scale: Option<f64>,
    #[serde(default)]
    pub ear_spacing: Option<f64>,
    #[serde(default)]
    pub ear_tilt: Option<f64>,
    #[serde(default)]
    pub eye_squint: Option<f64>,
    #[serde(default)]
    pub eye_scale: Option<f64>,
    #[serde(default)]
    pub eye_aspect: Option<f64>,
    #[serde(default)]
    pub eye_spacing: Option<f64>,
    #[serde(default)]
    pub eye_offset_y: Option<f64>,
    #[serde(default)]
    pub eye_tilt: Option<f64>,
    #[serde(default)]
    pub pupil_shape: Option<String>,
    #[serde(default)]
    pub pupil_scale: Option<f64>,
    #[serde(default)]
    pub right_eye_color_top: Option<String>,
    #[serde(default)]
    pub right_eye_color_bottom: Option<String>,
    #[serde(default)]
    pub nose_shape: Option<String>,
    #[serde(default)]
    pub nose_scale: Option<f64>,
    #[serde(default)]
    pub nose_offset_y: Option<f64>,
    #[serde(default)]
    pub mouth_shape: Option<String>,
    #[serde(default)]
    pub mouth_scale: Option<f64>,
    #[serde(default)]
    pub mouth_offset_y: Option<f64>,
    #[serde(default)]
    pub whisker_length: Option<f64>,
    #[serde(default)]
    pub eyebrow_style: Option<String>,
    #[serde(default)]
    pub eyebrow_color: Option<String>,
    #[serde(default)]
    pub blush_always: Option<bool>,
    #[serde(default)]
    pub blush_scale: Option<f64>,
    #[serde(default)]
    pub body_chubbiness: Option<f64>,

    // Unique pet birthmarks / patches
    #[serde(default)]
    pub spots: Vec<CatSpot>,
}

fn default_eye_top() -> String {
    "#d4f044".to_string()
}

pub fn cats_path() -> PathBuf {
    crate::config::app_data_dir().join("cats.json")
}

pub fn sanitize_cat_id(raw: &str) -> String {
    let cleaned: String = raw
        .trim()
        .to_lowercase()
        .chars()
        .map(|c| {
            if c.is_ascii_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '-'
            }
        })
        .collect();
    let trimmed = cleaned.trim_matches('-').to_string();
    if trimmed.is_empty() {
        "custom-cat".to_string()
    } else {
        trimmed.chars().take(36).collect()
    }
}

pub fn cat_images_dir() -> PathBuf {
    crate::config::app_data_dir().join("cat-images")
}

pub fn cat_image_dir(id: &str) -> PathBuf {
    cat_images_dir().join(sanitize_cat_id(id))
}

const PNG_SIGNATURE: [u8; 8] = [137, 80, 78, 71, 13, 10, 26, 10];
const MAX_IMAGE_BYTES: u64 = 12 * 1024 * 1024;

fn read_png_header(path: &std::path::Path) -> Result<(u32, u32, u8, u8), String> {
    use std::io::Read;
    let mut file = std::fs::File::open(path).map_err(|e| format!("Cannot open image: {}", e))?;
    let mut buf = [0u8; 29];
    file.read_exact(&mut buf)
        .map_err(|e| format!("Cannot read PNG header: {}", e))?;
    if buf[0..8] != PNG_SIGNATURE {
        return Err("Image is not a valid PNG file".to_string());
    }
    if u32::from_be_bytes([buf[8], buf[9], buf[10], buf[11]]) != 13 {
        return Err("Invalid PNG IHDR chunk length".to_string());
    }
    if &buf[12..16] != &b"IHDR"[..] {
        return Err("PNG first chunk is not IHDR".to_string());
    }
    let width = u32::from_be_bytes([buf[16], buf[17], buf[18], buf[19]]);
    let height = u32::from_be_bytes([buf[20], buf[21], buf[22], buf[23]]);
    let bit_depth = buf[24];
    let color_type = buf[25];
    if buf[26] != 0 || buf[27] != 0 {
        return Err("Unsupported PNG compression or filter method".to_string());
    }
    if bit_depth != 8 {
        return Err("PNG must use 8-bit color depth".to_string());
    }
    if color_type != 2 && color_type != 6 {
        return Err("PNG must be RGB or RGBA color type".to_string());
    }
    Ok((width, height, bit_depth, color_type))
}

pub fn validate_image_asset(path: &std::path::Path, label: &str) -> Result<(), String> {
    let meta =
        std::fs::metadata(path).map_err(|e| format!("Cannot read image '{}': {}", label, e))?;
    if !meta.is_file() {
        return Err(format!("Image '{}' is not a file", label));
    }
    if meta.len() == 0 || meta.len() > MAX_IMAGE_BYTES {
        return Err(format!(
            "Image '{}' size must be between 1 byte and 12 MB",
            label
        ));
    }
    let (width, height, _, _) = read_png_header(path)?;
    if width != default_image_width() || height != default_image_height() {
        return Err(format!(
            "Image '{}' must be {}x{} PNG, got {}x{}",
            label,
            default_image_width(),
            default_image_height(),
            width,
            height
        ));
    }
    Ok(())
}

fn base64_encode(data: &[u8]) -> String {
    const TABLE: &[u8; 64] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut out = String::with_capacity((data.len() + 2) / 3 * 4);
    let mut i = 0;
    while i < data.len() {
        let a = data[i];
        let b = if i + 1 < data.len() { data[i + 1] } else { 0 };
        let c = if i + 2 < data.len() { data[i + 2] } else { 0 };
        out.push(TABLE[(a >> 2) as usize] as char);
        out.push(TABLE[(((a & 0x03) << 4) | (b >> 4)) as usize] as char);
        if i + 1 < data.len() {
            out.push(TABLE[(((b & 0x0f) << 2) | (c >> 6)) as usize] as char);
        } else {
            out.push('=');
        }
        if i + 2 < data.len() {
            out.push(TABLE[(c & 0x3f) as usize] as char);
        } else {
            out.push('=');
        }
        i += 3;
    }
    out
}

fn remove_cat_image_dir(id: &str) {
    let dir = cat_image_dir(id);
    if dir.exists() {
        let _ = fs::remove_dir_all(dir);
    }
}

pub fn import_image_cat_files(
    id_raw: &str,
    name_raw: &str,
    images: &serde_json::Value,
    colors: &serde_json::Value,
    anchors: &serde_json::Value,
    pet: &serde_json::Value,
) -> Result<CatSkinConfig, String> {
    use std::collections::BTreeMap;

    let id = sanitize_cat_id(id_raw);
    let name = {
        let trimmed = name_raw.trim();
        if trimmed.is_empty() {
            id.clone()
        } else {
            trimmed.to_string()
        }
    };
    let obj = images.as_object().ok_or_else(|| {
        "Missing required 'images' object with at least an 'idle' PNG path".to_string()
    })?;

    let mut files: BTreeMap<String, String> = BTreeMap::new();
    for (expr, value) in obj {
        if !matches!(
            expr.as_str(),
            "idle" | "blink" | "shy" | "happy" | "angry" | "curious"
        ) {
            return Err(format!(
                "Unsupported image expression '{}'. Use idle, blink, shy, happy, angry, or curious.",
                expr
            ));
        }
        let path_str = value
            .as_str()
            .ok_or_else(|| format!("Image path for '{}' must be a string", expr))?;
        let path = std::path::Path::new(path_str);
        validate_image_asset(path, expr)?;
        files.insert(expr.clone(), path_str.to_string());
    }
    if !files.contains_key("idle") {
        return Err("Missing required 'idle' image".to_string());
    }

    let dest_dir = cat_image_dir(&id);
    fs::create_dir_all(&dest_dir).map_err(|e| format!("Cannot create image directory: {}", e))?;
    let mut asset_names = BTreeMap::new();
    for (expr, source) in files {
        let filename = format!("{}.png", expr);
        let dest = dest_dir.join(&filename);
        fs::copy(&source, &dest).map_err(|e| format!("Cannot copy '{}' image: {}", expr, e))?;
        asset_names.insert(expr, filename);
    }

    let string_arg = |key: &str, default: &str| -> String {
        pet.get(key)
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
            .trim()
            .to_string()
    };
    let pet_type = string_arg("petType", "cat").to_lowercase();
    let derived_motion = match pet_type.as_str() {
        "cat" => "cat",
        "dog" => "dog",
        "bird" | "fish" => "none",
        _ => "generic",
    };
    let derived_tail = match pet_type.as_str() {
        "cat" => "cat",
        "dog" => "wag",
        _ => "none",
    };
    let derived_paw = match pet_type.as_str() {
        "cat" => "crop",
        "dog" | "rabbit" => "crop",
        _ => "none",
    };
    let motion_profile = string_arg("motionProfile", derived_motion).to_lowercase();
    let tail_mode = string_arg("tailMode", derived_tail).to_lowercase();
    let paw_mode = string_arg("pawMode", derived_paw).to_lowercase();
    let emoji = match pet_type.as_str() {
        "dog" => "🐕",
        "rabbit" => "🐇",
        "bird" => "🐦",
        "fish" => "🐟",
        "other" => "🐾",
        _ => "🐈",
    };

    let image_skin = serde_json::json!({
        "idle": asset_names.get("idle").unwrap(),
        "blink": asset_names.get("blink"),
        "shy": asset_names.get("shy"),
        "happy": asset_names.get("happy"),
        "angry": asset_names.get("angry"),
        "curious": asset_names.get("curious"),
        "headBox": anchors.get("headBox").cloned().unwrap_or(serde_json::Value::Null),
        "leftPawBox": anchors.get("leftPawBox").cloned().unwrap_or(serde_json::Value::Null),
        "rightPawBox": anchors.get("rightPawBox").cloned().unwrap_or(serde_json::Value::Null),
        "tailAnchor": anchors.get("tailAnchor").cloned().unwrap_or(serde_json::Value::Null),
        "petType": pet_type.clone(),
        "motionProfile": motion_profile,
        "tailMode": tail_mode,
        "pawMode": paw_mode,
        "width": default_image_width(),
        "height": default_image_height()
    });
    let color = |key: &str, default: &str| -> String {
        colors
            .get(key)
            .and_then(|v| v.as_str())
            .filter(|s| !s.trim().is_empty())
            .unwrap_or(default)
            .to_string()
    };
    let mut cat_json = serde_json::json!({
        "id": id,
        "name": name,
        "kind": "image",
        "imageSkin": image_skin,
        "furColor": color("furColor", "#ffffff"),
        "pawColor": color("pawColor", &color("furColor", "#f5efe6")),
        "tailColor": color("tailColor", &color("furColor", "#f5efe6")),
        "tailTipColor": color("tailTipColor", &color("furColor", "#e7d9c6")),
        "outlineColor": color("outlineColor", "#6b5b4d"),
        "accentColor": color("accentColor", "#c8f538"),
        "accentSideColor": color("accentSideColor", "#8cb014"),
        "pattern": "solid",
        "emoji": emoji
    });
    if let Some(value) = colors.get("noseColor").and_then(|v| v.as_str()) {
        cat_json["noseColor"] = serde_json::Value::String(value.to_string());
    }
    if let Some(value) = colors.get("eyeColorTop").and_then(|v| v.as_str()) {
        cat_json["eyeColorTop"] = serde_json::Value::String(value.to_string());
    }
    if let Some(value) = colors.get("eyeColorBottom").and_then(|v| v.as_str()) {
        cat_json["eyeColorBottom"] = serde_json::Value::String(value.to_string());
    }
    serde_json::from_value(cat_json).map_err(|e| format!("Invalid generated cat config: {}", e))
}

pub fn get_cat_image_data_urls(id_raw: &str) -> Result<serde_json::Value, String> {
    let id = sanitize_cat_id(id_raw);
    let cat = all_cats()
        .into_iter()
        .find(|c| c.id == id)
        .ok_or_else(|| format!("Cat '{}' not found", id))?;
    if cat.kind != "image" {
        return Err(format!("Cat '{}' is not an image skin", id));
    }
    let skin = cat
        .image_skin
        .ok_or_else(|| format!("Image skin manifest missing for '{}'", id))?;
    let dir = cat_image_dir(&id);
    let mut result = serde_json::Map::new();
    let entries = [
        ("idle", skin.idle.as_str()),
        ("blink", skin.blink.as_deref().unwrap_or("")),
        ("shy", skin.shy.as_deref().unwrap_or("")),
        ("happy", skin.happy.as_deref().unwrap_or("")),
        ("angry", skin.angry.as_deref().unwrap_or("")),
        ("curious", skin.curious.as_deref().unwrap_or("")),
    ];
    for (expr, filename) in entries {
        if filename.is_empty() {
            continue;
        }
        let path = dir.join(filename);
        let bytes = match fs::read(&path) {
            Ok(b) => b,
            Err(_) => continue,
        };
        result.insert(
            expr.to_string(),
            serde_json::Value::String(format!("data:image/png;base64,{}", base64_encode(&bytes))),
        );
    }
    if !result.contains_key("idle") {
        return Err(format!("No readable idle image found for '{}'", id));
    }
    result.insert("width".to_string(), serde_json::Value::from(skin.width));
    result.insert("height".to_string(), serde_json::Value::from(skin.height));
    Ok(serde_json::Value::Object(result))
}

pub fn builtin_cats() -> Vec<CatSkinConfig> {
    vec![
        CatSkinConfig {
            id: "black".to_string(),
            name: "小黑猫".to_string(),
            emoji: Some("🐈‍⬛".to_string()),
            builtin: true,
            kind: "params".to_string(),
            image_skin: None,
            fur_color: "#141314".to_string(),
            fur_secondary_color: None,
            outline_color: None,
            leg_line_color: Some("rgba(210, 212, 216, 0.64)".to_string()),
            pattern: Some("solid".to_string()),
            mask_color: None,
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: None,
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#141314".to_string()),
            ear_tip_color: None,
            ear_inner_color: None,
            ear_tuft_color: None,
            tail_color: Some("#141314".to_string()),
            tail_tip_color: None,
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#d4f044".to_string(),
            eye_color_bottom: Some("#d4f044".to_string()),
            pupil_color: Some("#0e0e10".to_string()),
            eye_catchlight: Some(false),
            eye_rim_color: None,
            squint_color: Some("#d4f044".to_string()),
            squint_glow_color: None,
            nose_color: None,
            mouth_color: None,
            blush_color: None,
            whisker_color: Some("rgba(205, 208, 214, 0.54)".to_string()),
            arm_color: Some("#141314".to_string()),
            paw_color: Some("#141314".to_string()),
            paw_outline_color: None,
            arm_crease_color: Some("rgba(216, 218, 222, 0.64)".to_string()),
            accent_color: Some("#d2f244".to_string()),
            accent_side_color: Some("#8cb014".to_string()),
            spots: vec![],
            ..Default::default()
        },
        CatSkinConfig {
            id: "ragdoll".to_string(),
            name: "布偶猫".to_string(),
            emoji: Some("🐱".to_string()),
            builtin: true,
            kind: "params".to_string(),
            image_skin: None,
            fur_color: "#fbf9f3".to_string(),
            fur_secondary_color: Some("#e8e2d6".to_string()),
            outline_color: Some("#5d5148".to_string()),
            leg_line_color: Some("rgba(93, 81, 72, 0.65)".to_string()),
            pattern: Some("bicolor".to_string()),
            mask_color: Some("#9e8e7f".to_string()),
            forehead_bridge_color: Some("#d0c2b0".to_string()),
            flank_color: Some("#8a7b6c".to_string()),
            belly_bib_color: Some("#fbf9f3".to_string()),
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#8b7c6e".to_string()),
            ear_tip_color: Some("#463b33".to_string()),
            ear_inner_color: Some("#dec4be".to_string()),
            ear_tuft_color: Some("#fcf9f2".to_string()),
            tail_color: Some("#726356".to_string()),
            tail_tip_color: Some("#584b40".to_string()),
            tail_fluffy: Some(true),
            tail_stripes: Some(false),
            eye_color_top: "#2c5594".to_string(),
            eye_color_bottom: Some("#a3d2f2".to_string()),
            pupil_color: Some("#101624".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(34, 39, 54, 0.85)".to_string()),
            squint_color: Some("#212533".to_string()),
            squint_glow_color: Some("rgba(174, 224, 255, 0.72)".to_string()),
            nose_color: Some("#ee8e9e".to_string()),
            mouth_color: Some("rgba(72, 77, 92, 0.80)".to_string()),
            blush_color: Some("#f492a6".to_string()),
            whisker_color: Some("rgba(98, 86, 76, 0.52)".to_string()),
            arm_color: Some("#f9f6ef".to_string()),
            paw_color: Some("#fcfaf4".to_string()),
            paw_outline_color: Some("#5d5148".to_string()),
            arm_crease_color: None,
            accent_color: Some("#7ac7ff".to_string()),
            accent_side_color: Some("#4690d8".to_string()),
            spots: vec![],
            ..Default::default()
        },
        CatSkinConfig {
            id: "orange-tabby".to_string(),
            name: "大橘猫".to_string(),
            emoji: Some("🍊".to_string()),
            builtin: true,
            kind: "params".to_string(),
            image_skin: None,
            fur_color: "#f2a452".to_string(),
            fur_secondary_color: Some("#e38c38".to_string()),
            outline_color: Some("#6b4322".to_string()),
            leg_line_color: Some("rgba(107, 67, 34, 0.60)".to_string()),
            pattern: Some("tabby".to_string()),
            mask_color: None,
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: Some("#fdf6e8".to_string()),
            stripe_color: Some("#b85d19".to_string()),
            calico_patch_color: None,
            ear_outer_color: Some("#e38c38".to_string()),
            ear_tip_color: None,
            ear_inner_color: Some("#f3b9b5".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#eb9640".to_string()),
            tail_tip_color: Some("#b85d19".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(true),
            eye_color_top: "#b86b14".to_string(),
            eye_color_bottom: Some("#ffd369".to_string()),
            pupil_color: Some("#141210".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(82, 52, 24, 0.78)".to_string()),
            squint_color: Some("#523318".to_string()),
            squint_glow_color: None,
            nose_color: Some("#ee8d98".to_string()),
            mouth_color: Some("rgba(92, 62, 36, 0.80)".to_string()),
            blush_color: Some("#f596a2".to_string()),
            whisker_color: Some("rgba(107, 67, 34, 0.56)".to_string()),
            arm_color: Some("#f2a452".to_string()),
            paw_color: Some("#fdf6e8".to_string()),
            paw_outline_color: Some("#6b4322".to_string()),
            arm_crease_color: None,
            accent_color: Some("#ffb347".to_string()),
            accent_side_color: Some("#cc7a16".to_string()),
            spots: vec![],
            ..Default::default()
        },
        CatSkinConfig {
            id: "calico".to_string(),
            name: "三花猫".to_string(),
            emoji: Some("🌸".to_string()),
            builtin: true,
            kind: "params".to_string(),
            image_skin: None,
            fur_color: "#fcfaf5".to_string(),
            fur_secondary_color: Some("#f1ece2".to_string()),
            outline_color: Some("#4f4640".to_string()),
            leg_line_color: Some("rgba(79, 70, 64, 0.60)".to_string()),
            pattern: Some("calico".to_string()),
            mask_color: Some("#ea9446".to_string()),
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: None,
            stripe_color: None,
            calico_patch_color: Some("#3c3634".to_string()),
            ear_outer_color: Some("#3c3634".to_string()),
            ear_tip_color: None,
            ear_inner_color: Some("#f2bfc4".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#3c3634".to_string()),
            tail_tip_color: Some("#ea9446".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#5a8f3d".to_string(),
            eye_color_bottom: Some("#c9e87c".to_string()),
            pupil_color: Some("#101412".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(46, 44, 42, 0.80)".to_string()),
            squint_color: Some("#383230".to_string()),
            squint_glow_color: None,
            nose_color: Some("#ef95a2".to_string()),
            mouth_color: Some("rgba(76, 68, 66, 0.80)".to_string()),
            blush_color: Some("#f498a8".to_string()),
            whisker_color: Some("rgba(86, 76, 70, 0.56)".to_string()),
            arm_color: Some("#fcfaf5".to_string()),
            paw_color: Some("#fcfaf5".to_string()),
            paw_outline_color: Some("#4f4640".to_string()),
            arm_crease_color: None,
            accent_color: Some("#ffa6c1".to_string()),
            accent_side_color: Some("#cc6c8b".to_string()),
            spots: vec![],
            ..Default::default()
        },
        CatSkinConfig {
            id: "tuxedo".to_string(),
            name: "奶牛猫".to_string(),
            emoji: Some("🐄".to_string()),
            builtin: true,
            kind: "params".to_string(),
            image_skin: None,
            fur_color: "#1d1f24".to_string(),
            fur_secondary_color: Some("#15171b".to_string()),
            outline_color: Some("#141519".to_string()),
            leg_line_color: Some("rgba(120, 126, 138, 0.58)".to_string()),
            pattern: Some("tuxedo".to_string()),
            mask_color: None,
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: Some("#faf9f5".to_string()),
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#1d1f24".to_string()),
            ear_tip_color: None,
            ear_inner_color: Some("#dfb6bc".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#1d1f24".to_string()),
            tail_tip_color: Some("#faf9f5".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#6db840".to_string(),
            eye_color_bottom: Some("#d8f568".to_string()),
            pupil_color: Some("#0e1012".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: None,
            squint_color: Some("#c8f052".to_string()),
            squint_glow_color: None,
            nose_color: Some("#ee9aa6".to_string()),
            mouth_color: Some("rgba(56, 60, 68, 0.78)".to_string()),
            blush_color: Some("#f492a6".to_string()),
            whisker_color: Some("rgba(214, 218, 224, 0.62)".to_string()),
            arm_color: Some("#1d1f24".to_string()),
            paw_color: Some("#faf9f5".to_string()),
            paw_outline_color: Some("#2c2f38".to_string()),
            arm_crease_color: Some("rgba(216, 218, 222, 0.56)".to_string()),
            accent_color: Some("#7ee8a6".to_string()),
            accent_side_color: Some("#3aa666".to_string()),
            spots: vec![],
            ..Default::default()
        },
        CatSkinConfig {
            id: "siamese".to_string(),
            name: "暹罗猫".to_string(),
            emoji: Some("🤎".to_string()),
            builtin: true,
            kind: "params".to_string(),
            image_skin: None,
            fur_color: "#f3eadb".to_string(),
            fur_secondary_color: Some("#e2d4be".to_string()),
            outline_color: Some("#4c3b30".to_string()),
            leg_line_color: Some("rgba(76, 59, 48, 0.58)".to_string()),
            pattern: Some("siamese".to_string()),
            mask_color: Some("#4a382c".to_string()),
            forehead_bridge_color: None,
            flank_color: Some("#cbb9a0".to_string()),
            belly_bib_color: None,
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: Some("#3e2e24".to_string()),
            ear_tip_color: Some("#2c2018".to_string()),
            ear_inner_color: Some("#bfa494".to_string()),
            ear_tuft_color: None,
            tail_color: Some("#4a382c".to_string()),
            tail_tip_color: Some("#2c2018".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#245ab8".to_string(),
            eye_color_bottom: Some("#8ad4ff".to_string()),
            pupil_color: Some("#0e1320".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: Some("rgba(28, 22, 18, 0.80)".to_string()),
            squint_color: Some("#8ad4ff".to_string()),
            squint_glow_color: None,
            nose_color: Some("#3c2b22".to_string()),
            mouth_color: Some("rgba(56, 42, 34, 0.78)".to_string()),
            blush_color: Some("#e89aa6".to_string()),
            whisker_color: Some("rgba(98, 82, 70, 0.58)".to_string()),
            arm_color: Some("#5a4638".to_string()),
            paw_color: Some("#3c2c22".to_string()),
            paw_outline_color: Some("#2c2018".to_string()),
            arm_crease_color: Some("rgba(220, 208, 194, 0.45)".to_string()),
            accent_color: Some("#72c4ff".to_string()),
            accent_side_color: Some("#3a84c8".to_string()),
            spots: vec![],
            ..Default::default()
        },
        CatSkinConfig {
            id: "dafeiyu".to_string(),
            name: "大肥鱼".to_string(),
            emoji: Some("🐳".to_string()),
            builtin: true,
            kind: "params".to_string(),
            image_skin: None,
            fur_color: "#2957a4".to_string(),
            fur_secondary_color: Some("#1d3269".to_string()),
            outline_color: Some("#16203d".to_string()),
            leg_line_color: None,
            pattern: Some("solid".to_string()),
            mask_color: None,
            forehead_bridge_color: None,
            flank_color: None,
            belly_bib_color: None,
            stripe_color: None,
            calico_patch_color: None,
            ear_outer_color: None,
            ear_tip_color: None,
            ear_inner_color: None,
            ear_tuft_color: None,
            tail_color: Some("#2957a4".to_string()),
            tail_tip_color: Some("#5cc8ff".to_string()),
            tail_fluffy: Some(false),
            tail_stripes: Some(false),
            eye_color_top: "#2563eb".to_string(),
            eye_color_bottom: Some("#5cc8ff".to_string()),
            pupil_color: Some("#101b36".to_string()),
            eye_catchlight: Some(true),
            eye_rim_color: None,
            squint_color: Some("#1e293b".to_string()),
            squint_glow_color: None,
            nose_color: None,
            mouth_color: None,
            blush_color: Some("#ff6e94".to_string()),
            whisker_color: None,
            arm_color: Some("#232745".to_string()),
            paw_color: Some("#fde7df".to_string()),
            paw_outline_color: Some("#3d2c35".to_string()),
            arm_crease_color: None,
            accent_color: Some("#5cc8ff".to_string()),
            accent_side_color: Some("#2563eb".to_string()),
            spots: vec![],
            ..Default::default()
        },
    ]
}

pub fn load_custom_cats() -> Vec<CatSkinConfig> {
    let path = cats_path();
    if let Ok(content) = fs::read_to_string(&path) {
        if let Ok(mut parsed) = serde_json::from_str::<Vec<CatSkinConfig>>(&content) {
            for c in &mut parsed {
                c.id = sanitize_cat_id(&c.id);
                c.builtin = false;
            }
            return parsed;
        }
    }
    vec![]
}

pub fn save_custom_cats(cats: &[CatSkinConfig]) -> Result<(), String> {
    let path = cats_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| e.to_string())?;
    }
    let json = serde_json::to_string_pretty(cats).map_err(|e| e.to_string())?;
    fs::write(path, json).map_err(|e| e.to_string())
}

pub fn all_cats() -> Vec<CatSkinConfig> {
    let mut list = builtin_cats();
    let custom = load_custom_cats();
    for c in custom {
        if let Some(existing) = list.iter_mut().find(|x| x.id == c.id) {
            // Allow user to customize even built-in look while preserving id
            let was_builtin = existing.builtin;
            *existing = c;
            existing.builtin = was_builtin;
        } else {
            list.push(c);
        }
    }
    list
}

fn clamp_opt(value: &mut Option<f64>, lo: f64, hi: f64) {
    if let Some(v) = value.as_mut() {
        if !v.is_finite() {
            *value = None;
        } else {
            *v = v.clamp(lo, hi);
        }
    }
}

fn normalize_choice(value: &mut Option<String>, allowed: &[&str]) {
    if let Some(raw) = value.as_mut() {
        let mut normalized = raw.trim().to_lowercase().replace('_', "-");
        normalized = match normalized.as_str() {
            "tibetan-fox" | "fox-square" => "square".to_string(),
            "fennec" => "wide".to_string(),
            "scottish-fold" => "folded".to_string(),
            "bold" => "thick".to_string(),
            other => other.to_string(),
        };
        if allowed.contains(&normalized.as_str()) {
            *raw = normalized;
        } else {
            *value = None;
        }
    }
}

fn sanitize_geometry(cat: &mut CatSkinConfig) {
    normalize_choice(
        &mut cat.face_shape,
        &["round", "square", "wide", "fox", "oval"],
    );
    normalize_choice(
        &mut cat.ear_shape,
        &["cat", "round", "tall", "small", "wide", "folded", "floppy"],
    );
    normalize_choice(
        &mut cat.pupil_shape,
        &["oval", "round", "slit", "dot", "star"],
    );
    normalize_choice(
        &mut cat.nose_shape,
        &["cat", "round", "wide", "small", "none"],
    );
    normalize_choice(
        &mut cat.mouth_shape,
        &["w", "smile", "flat", "open", "blep", "none"],
    );
    normalize_choice(
        &mut cat.eyebrow_style,
        &["none", "soft", "thick", "angry", "worried"],
    );

    clamp_opt(&mut cat.head_width, 0.78, 1.32);
    clamp_opt(&mut cat.jaw_squareness, 0.0, 1.0);
    clamp_opt(&mut cat.ear_scale, 0.55, 1.55);
    clamp_opt(&mut cat.ear_spacing, 0.70, 1.35);
    clamp_opt(&mut cat.ear_tilt, -0.45, 0.65);
    clamp_opt(&mut cat.eye_squint, 0.0, 0.75);
    clamp_opt(&mut cat.eye_scale, 0.55, 1.45);
    clamp_opt(&mut cat.eye_aspect, 0.60, 1.40);
    clamp_opt(&mut cat.eye_spacing, 0.72, 1.35);
    clamp_opt(&mut cat.eye_offset_y, -1.0, 1.0);
    clamp_opt(&mut cat.eye_tilt, -0.50, 0.50);
    clamp_opt(&mut cat.pupil_scale, 0.40, 1.45);
    clamp_opt(&mut cat.nose_scale, 0.50, 1.80);
    clamp_opt(&mut cat.nose_offset_y, -1.0, 1.0);
    clamp_opt(&mut cat.mouth_scale, 0.55, 1.70);
    clamp_opt(&mut cat.mouth_offset_y, -1.0, 1.0);
    clamp_opt(&mut cat.whisker_length, 0.0, 1.60);
    clamp_opt(&mut cat.blush_scale, 0.50, 1.60);
    clamp_opt(&mut cat.body_chubbiness, 0.80, 1.25);
}

pub fn upsert_custom_cat(mut cat: CatSkinConfig) -> Result<CatSkinConfig, String> {
    cat.id = sanitize_cat_id(&cat.id);
    if cat.name.trim().is_empty() {
        cat.name = cat.id.clone();
    }
    cat.builtin = false;
    sanitize_geometry(&mut cat);

    let mut custom = load_custom_cats();
    if let Some(existing) = custom.iter_mut().find(|c| c.id == cat.id) {
        *existing = cat.clone();
    } else {
        custom.push(cat.clone());
    }
    save_custom_cats(&custom)?;
    Ok(cat)
}

pub fn delete_custom_cat(id: &str) -> Result<bool, String> {
    let clean_id = sanitize_cat_id(id);
    let mut custom = load_custom_cats();
    let before = custom.len();
    custom.retain(|c| c.id != clean_id);
    if custom.len() == before {
        return Ok(false);
    }
    save_custom_cats(&custom)?;
    remove_cat_image_dir(&clean_id);
    Ok(true)
}

pub fn cat_exists(id: &str) -> bool {
    let clean = sanitize_cat_id(id);
    all_cats().iter().any(|c| c.id == clean)
}

pub fn cat_schema_guide() -> serde_json::Value {
    serde_json::json!({
        "description": "KuroCat Custom Desktop Pet Schema. Parameter-based skins are cat-oriented (upsert_cat/upsert_pet). For any real animal (dog, rabbit, bird, fish, other), use import_image_pet / import_image_cat with 224x278 8-bit RGB/RGBA PNG images and a pet object. What the reference image is stays what the desktop pet is; never force-cat an animal.",
        "imageSkin": {
            "tool": "import_image_cat",
            "requiredImages": ["idle"],
            "optionalImages": ["blink", "shy", "happy", "angry", "curious"],
            "size": "224x278",
            "format": "8-bit RGBA PNG only, transparent background required (corner alpha 0)",
            "config": "kind: 'image', imageSkin: { idle: 'idle.png', blink: 'blink.png', shy: 'shy.png', happy: 'happy.png', angry: 'angry.png', curious: 'curious.png', width: 224, height: 278 }",
            "anchors": "Optional normalized 0..1 boxes/points in imageSkin: headBox {x,y,w,h}, leftPawBox {x,y,w,h}, rightPawBox {x,y,w,h}, tailAnchor {x,y}. Paw boxes are cropped and placed on mouse/keyboard; tailAnchor moves the vector tail root.",
            "pet": "pet: { petType, motionProfile, tailMode, pawMode }. Defaults preserve legacy cat behavior. For non-cat animals set petType to dog/rabbit/bird/fish/other; cat tail/paws are disabled or adapted automatically.",
            "note": "Image skins force 2D Canvas rendering; 3D mode is unavailable for them. delete_cat / delete_pet removes the stored images."
        },
        "patterns": {
            "solid": "Single coat color (e.g., British Shorthair blue, white Persian, golden chinchilla, black cat)",
            "bicolor": "Ragdoll / bicolor inverted-V face mask (uses maskColor, foreheadBridgeColor, flankColor)",
            "tuxedo": "Black/dark hood & back with clean white chin/chest bib and white mittens (uses furColor + bellyBibColor + pawColor)",
            "tabby": "Forehead M stripes, cheek stripes, back/flank stripes, and ringed tail (uses furColor + stripeColor + bellyBibColor + tailStripes: true)",
            "calico": "Creamy white base with asymmetric warm orange & dark espresso patches (uses furColor + maskColor + calicoPatchColor)",
            "siamese": "Creamy body with dark seal/chocolate face mask, dark ears, dark paws, dark tail, sapphire eyes"
        },
        "contourOptions": {
            "faceShape": "round / square / wide / fox / oval. Aliases: tibetan-fox, fox-square -> square; fennec -> wide.",
            "headWidth": "0.78..1.32; default derived from faceShape (square 1.14, wide 1.12, fox 0.98, oval 0.93, round 1.0).",
            "jawSquareness": "0..1; flatter box cheeks for square/wide faces.",
            "earShape": "cat / round / tall / small / wide / folded / floppy. Aliases: scottish-fold -> folded.",
            "earScale": "0.55..1.55; earSpacing 0.70..1.35; earTilt -0.45..0.65 radians.",
            "bodyChubbiness": "0.80..1.25; scales torso width independently from head width."
        },
        "facialFeatureOptions": {
            "eyeScale": "0.55..1.45; eyeAspect 0.60..1.40; eyeSpacing 0.72..1.35; eyeOffsetY -1..1; eyeTilt -0.50..0.50.",
            "eyeSquint": "0..0.75 permanent half-lidded look; useful for Tibetan fox / sleepy faces.",
            "pupilShape": "oval / round / slit / dot / star; pupilScale 0.40..1.45.",
            "rightEyeColorTop / rightEyeColorBottom": "Independent iris colors for heterochromia; fall back to left eye colors.",
            "noseShape": "cat / round / wide / small / none; noseScale 0.50..1.80; noseOffsetY -1..1.",
            "mouthShape": "w / smile / flat / open / blep / none; mouthScale 0.55..1.70; mouthOffsetY -1..1.",
            "whiskerLength": "0..1.60; 0 hides whiskers for non-cat animals.",
            "eyebrowStyle": "none / soft / thick / angry / worried; alias bold -> thick; eyebrowColor is CSS color.",
            "blushAlways": "boolean; blushScale 0.50..1.60."
        },
        "spotsGuide": "Optional array of unique pet markings (spots) on 'head', 'body', 'leftArm', or 'rightArm', up to 16 spots. For head/body: x and y are normalized (-1..1). For leftArm/rightArm: x is 0..1 from shoulder to paw, y is lateral offset in px.",
        "examples": {
            "orangeTabby": {
                "id": "orange-tabby",
                "name": "大橘猫",
                "emoji": "🍊",
                "pattern": "tabby",
                "furColor": "#f2a452",
                "furSecondaryColor": "#e38c38",
                "outlineColor": "#6b4322",
                "bellyBibColor": "#fdf6e8",
                "stripeColor": "#b85d19",
                "earOuterColor": "#e38c38",
                "earInnerColor": "#f3b9b5",
                "tailColor": "#eb9640",
                "tailTipColor": "#b85d19",
                "tailStripes": true,
                "eyeColorTop": "#b86b14",
                "eyeColorBottom": "#ffd369",
                "eyeCatchlight": true,
                "noseColor": "#ee8d98",
                "blushColor": "#f596a2",
                "armColor": "#f2a452",
                "pawColor": "#fdf6e8",
                "accentColor": "#ffb347",
                "accentSideColor": "#cc7a16"
            },
            "tibetanFoxOddEye": {
                "id": "tibetan-fox-odd-eye",
                "name": "藏狐异瞳猫",
                "pattern": "solid",
                "furColor": "#c8793f",
                "furSecondaryColor": "#a95c2c",
                "outlineColor": "#5a3320",
                "earOuterColor": "#a95c2c",
                "earTipColor": "#5a3320",
                "eyeColorTop": "#ffd166",
                "eyeColorBottom": "#8c5a24",
                "rightEyeColorTop": "#7ec8e3",
                "rightEyeColorBottom": "#3a7fa5",
                "faceShape": "square",
                "headWidth": 1.14,
                "jawSquareness": 0.88,
                "earShape": "small",
                "earScale": 0.82,
                "earSpacing": 1.10,
                "eyeSquint": 0.34,
                "eyeSpacing": 1.08,
                "pupilShape": "slit",
                "noseShape": "wide",
                "mouthShape": "flat",
                "whiskerLength": 0.75,
                "eyebrowStyle": "angry",
                "accentColor": "#ffb347",
                "accentSideColor": "#cc7a16"
            },
            "calico": {
                "id": "calico",
                "name": "三花猫",
                "emoji": "🌸",
                "pattern": "calico",
                "furColor": "#fcfaf5",
                "outlineColor": "#4f4640",
                "maskColor": "#ea9446",
                "calicoPatchColor": "#3c3634",
                "earOuterColor": "#3c3634",
                "earInnerColor": "#f2bfc4",
                "tailColor": "#3c3634",
                "tailTipColor": "#ea9446",
                "eyeColorTop": "#5a8f3d",
                "eyeColorBottom": "#c9e87c",
                "eyeCatchlight": true,
                "noseColor": "#ef95a2",
                "blushColor": "#f498a8",
                "pawColor": "#fcfaf5",
                "accentColor": "#ffa6c1",
                "accentSideColor": "#cc6c8b"
            },
            "tuxedo": {
                "id": "tuxedo",
                "name": "奶牛猫",
                "emoji": "🐄",
                "pattern": "tuxedo",
                "furColor": "#1d1f24",
                "outlineColor": "#141519",
                "bellyBibColor": "#faf9f5",
                "earInnerColor": "#dfb6bc",
                "tailColor": "#1d1f24",
                "tailTipColor": "#faf9f5",
                "eyeColorTop": "#6db840",
                "eyeColorBottom": "#d8f568",
                "eyeCatchlight": true,
                "noseColor": "#ee9aa6",
                "armColor": "#1d1f24",
                "pawColor": "#faf9f5",
                "pawOutlineColor": "#2c2f38",
                "accentColor": "#7ee8a6",
                "accentSideColor": "#3aa666"
            },
            "siamese": {
                "id": "siamese",
                "name": "暹罗猫",
                "emoji": "🤎",
                "pattern": "siamese",
                "furColor": "#f3eadb",
                "furSecondaryColor": "#e2d4be",
                "outlineColor": "#4c3b30",
                "maskColor": "#4a382c",
                "earOuterColor": "#3e2e24",
                "earTipColor": "#2c2018",
                "tailColor": "#4a382c",
                "tailTipColor": "#2c2018",
                "eyeColorTop": "#245ab8",
                "eyeColorBottom": "#8ad4ff",
                "eyeCatchlight": true,
                "noseColor": "#3c2b22",
                "armColor": "#5a4638",
                "pawColor": "#3c2c22",
                "accentColor": "#72c4ff",
                "accentSideColor": "#3a84c8"
            }
        }
    })
}
