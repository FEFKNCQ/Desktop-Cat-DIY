# KuroCat 自定义猫 Schema 离线参考

优先调用 MCP `get_cat_schema`；本文件用于离线参考。

KuroCat 支持两种皮肤：

- `kind: "params"`（默认）：参数化猫，`upsert_cat` 写入 JSON
- `kind: "image"`：图片猫，`import_image_cat` 导入本地 PNG

---

## 路线 A：参数化猫

### 最小 JSON

```json
{
  "id": "my-cat",
  "name": "我家猫",
  "furColor": "#f2a452"
}
```

### 字段总览

| 字段 | 类型 | 规则 |
|---|---|---|
| `id` | string | 小写 slug，`^[a-z0-9][a-z0-9_-]{0,35}$` |
| `name` | string | 非空显示名 |
| `furColor` | string | `#RGB` 或 `#RRGGBB` |
| `kind` | enum | 可省略；`params` 或 `image` |
| `emoji` | string | 菜单小图标 |
| `pattern` | enum | `solid` / `bicolor` / `tuxedo` / `tabby` / `calico` / `siamese` |
| `furSecondaryColor` / `outlineColor` / `legLineColor` | string | 颜色 |
| `maskColor` / `foreheadBridgeColor` / `flankColor` | string | bicolor / siamese |
| `bellyBibColor` / `stripeColor` / `calicoPatchColor` | string | 花纹 |
| `earOuterColor` / `earTipColor` / `earInnerColor` / `earTuftColor` | string | 耳朵 |
| `tailColor` / `tailTipColor` | string | 尾巴 |
| `tailFluffy` / `tailStripes` | boolean | 尾巴形态 |
| `eyeColorTop` / `eyeColorBottom` / `pupilColor` / `eyeRimColor` | string | 眼睛 |
| `eyeCatchlight` | boolean | 眼睛高光 |
| `noseColor` / `mouthColor` / `blushColor` / `whiskerColor` | string | 面部 |
| `armColor` / `pawColor` / `pawOutlineColor` / `armCreaseColor` | string | 爪子 |
| `accentColor` / `accentSideColor` | string | 键盘/鼠标高亮 |
| `spots` | array | 自定义斑点，最多 16 个 |

### 几何轮廓字段（对齐上游 v5.1.3+）

这些字段只作用于参数化几何猫，对图片皮肤无效。所有数值字段都是可选，省略时回落到作者默认值。

| 观察项 | 字段 | 合法值 / 范围 |
|---|---|---|
| 脸型 | `faceShape` | `round` / `square` / `wide` / `fox` / `oval` |
| 头宽 | `headWidth` | `0.78..1.32`；`square` 默认 1.14，`wide` 默认 1.12，`fox` 默认 0.98，`oval` 默认 0.93 |
| 下颌方正 | `jawSquareness` | `0..1`；方脸/藏狐脸用高值 |
| 耳型 | `earShape` | `cat` / `round` / `tall` / `small` / `wide` / `folded` / `floppy` |
| 耳朵大小与位置 | `earScale` / `earSpacing` / `earTilt` | `0.55..1.55` / `0.70..1.35` / `-0.45..0.65` |
| 眼型 | `eyeScale` / `eyeAspect` / `eyeSpacing` / `eyeOffsetY` / `eyeTilt` / `eyeSquint` | 见 `get_cat_schema` |
| 瞳孔 | `pupilShape` / `pupilScale` | `oval` / `round` / `slit` / `dot` / `star`；`0.40..1.45` |
| 异瞳 | `rightEyeColorTop` / `rightEyeColorBottom` | CSS 颜色；省略时回落到左眼 |
| 鼻型 | `noseShape` / `noseScale` / `noseOffsetY` | `cat` / `round` / `wide` / `small` / `none` |
| 嘴型 | `mouthShape` / `mouthScale` / `mouthOffsetY` | `w` / `smile` / `flat` / `open` / `blep` / `none` |
| 胡须 | `whiskerLength` | `0..1.60`，0 表示隐藏胡须 |
| 眉毛 | `eyebrowStyle` / `eyebrowColor` | `none` / `soft` / `thick` / `angry` / `worried` |
| 腮红 | `blushAlways` / `blushScale` | boolean / `0.50..1.60` |
| 体型 | `bodyChubbiness` | `0.80..1.25` |

别名：`tibetan-fox` / `fox-square` → `square`，`fennec` → `wide`，`scottish-fold` → `folded`，`bold` → `thick`。

### 照片观察映射（作者新说明）

按用户照片逐项确认，不要只看主色：

| 观察项 | 映射字段 |
|---|---|
| 毛色底色 | `furColor` / `furSecondaryColor` |
| 头部轮廓、脸型、下巴 | `faceShape` / `headWidth` / `jawSquareness` |
| 耳尖、耳内、耳型与耳距 | `earTipColor` / `earInnerColor` / `earOuterColor` / `earShape` / `earScale` / `earSpacing` / `earTilt` |
| 鼻尖、嘴部、胡须 | `noseColor` / `mouthColor` / `whiskerColor` / `noseShape` / `mouthShape` / `whiskerLength` |
| 瞳色、异瞳、眼型 | `eyeColorTop` / `eyeColorBottom` / `pupilColor` / `rightEyeColorTop` / `rightEyeColorBottom` / `eyeScale` / `eyeAspect` / `eyeSquint` |
| 虎斑 / 三花 / 重点色 | `pattern` + `stripeColor` / `calicoPatchColor` / `maskColor` |
| 斑块位置 | `spots`，最多 16 处 |
| 键盘高亮色 | `accentColor` / `accentSideColor` |

### 花纹映射

| pattern | 适用照片 |
|---|---|
| `solid` | 纯色猫 |
| `bicolor` | 布偶 / 双色脸罩 |
| `tuxedo` | 奶牛猫 / 白手套 / 白胸口 |
| `tabby` | 橘猫 / 狸花 / 虎斑 |
| `calico` | 三花 / 玳瑁近似 |
| `siamese` | 暹罗 / 重点色 |

### spots 坐标

```json
{
  "part": "head",
  "x": -0.35,
  "y": -0.15,
  "rx": 7,
  "ry": 5,
  "rotation": 0.2,
  "color": "#b85d19",
  "opacity": 0.8
}
```

- `part`：`head` / `body` / `leftArm` / `rightArm`
- head/body 的 `x/y`：`-1..1`
- leftArm/rightArm 的 `x`：`0..1`，`y` 为侧向像素偏移
- `rx/ry` 建议至少 2
- 最多 16 个，3D 渲染会截断多余斑点

### MCP 写入

```json
{
  "name": "upsert_cat",
  "arguments": {
    "cat": { "...": "CatSkinConfig" },
    "activate": true
  }
}
```

---

## 路线 B：图片桌宠（任意动物）

**不要猫化**：图片里是什么动物就做什么动物。

### 图片硬约束

| 项 | 要求 |
|---|---|
| 尺寸 | **224 × 278** |
| 格式 | **8-bit RGBA PNG** |
| 背景 | 必须透明，四角 alpha 必须为 0；RGB/不透明背景会被拒绝 |
| 大小 | 单张 ≤ 12 MB |
| 内容 | 只含参考动物主体，无背景/文字/水印 |
| 存储 | 复制到 `<app_data>/cat-images/<id>/` |
| 渲染 | 仅 2D Canvas，3D 不可用 |

### 表情文件

| key | 必填 | 用途 |
|---|---|---|
| `idle` | 是 | 默认 |
| `blink` | 否 | 眨眼 |
| `shy` | 否 | 困倦 / 害羞 |
| `happy` | 否 | 被摸 / 按键开心 |
| `angry` | 否 | 生气 / 敲桌 |
| `curious` | 否 | 好奇 / 歪头 |

缺少可选表情时复用 `idle` 与通用形变反馈。

### 导入配置

```json
{
  "id": "my-photo-cat",
  "name": "我家猫（照片皮肤）",
  "pet": {
    "petType": "cat",
    "motionProfile": "cat",
    "tailMode": "cat",
    "pawMode": "vector"
  },
  "images": {
    "idle": "C:\\path\\to\\my-cat-idle.png",
    "blink": "C:\\path\\to\\my-cat-blink.png",
    "angry": "C:\\path\\to\\my-cat-angry.png",
    "curious": "C:\\path\\to\\my-cat-curious.png"
  },
  "anchors": {
    "headBox": { "x": 0.28, "y": 0.08, "w": 0.44, "h": 0.34 },
    "leftPawBox": { "x": 0.18, "y": 0.62, "w": 0.24, "h": 0.18 },
    "rightPawBox": { "x": 0.58, "y": 0.62, "w": 0.24, "h": 0.18 },
    "tailAnchor": { "x": 0.82, "y": 0.72 }
  },
  "activate": true
}
```

`anchors` 全部可选，均为原图 0..1 归一化坐标。`headBox` 决定歪头形变中心，`leftPawBox` / `rightPawBox` 用于从图片裁出真实爪子贴到鼠标/键盘，`tailAnchor` 决定叠加尾巴根部。

`pet` 全部可选，默认兼容猫：

- `petType`：`cat` / `dog` / `rabbit` / `bird` / `fish` / `other`
- `motionProfile`：`cat` / `dog` / `generic` / `none`
- `tailMode`：`cat` / `wag` / `none` / `image`
- `pawMode`：`vector` / `crop` / `none`

非猫动物不要填 cat；鸟/鱼等无爪无尾动物应使用 `tailMode: "none"`、`pawMode: "none"`。

### MCP 工具

```json
{
  "name": "import_image_cat",
  "arguments": {
    "id": "my-photo-cat",
    "name": "我家猫（照片皮肤）",
    "images": {
      "idle": "C:\\path\\to\\my-cat-idle.png"
    },
    "activate": true
  }
}
```

写入后：

- `renderMode` 自动切为 `2d`
- 前端通过 `get_cat_images` 读取 data URL 并绘制
- `delete_cat` 会删除图片目录

### 校验脚本

```bash
node skills/My-Cat/scripts/import_image_cat.mjs image-cat.json
```

脚本会检查 PNG 签名、IHDR 尺寸、bit depth、color type 和文件大小。

---

## 内置 ID 不要复用

```text
black
calico
dafeiyu
orange-tabby
ragdoll
siamese
tuxedo
```

自定义猫请使用自己的专属 slug，例如 `my-orange-cat`、`photo-cat-luna`。
