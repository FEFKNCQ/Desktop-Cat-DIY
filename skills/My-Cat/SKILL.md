---
name: My-Cat
description: 根据用户上传的至少一张参考图片，为 Desktop-Cat-DIY / KuroCat 生成尽量还原猫咪形状的“作者风格几何猫”，并直接部署到本机、启动、导入、切换。默认按原作者实现走参数化路线：get_cat_schema → 分析照片 → 生成 CatSkinConfig → upsert_cat(activate:true) 热切换，无需重启；上传图片只用于分析毛色、花纹、瞳色、脸型和键盘高亮色，不得生成写实立绘或透明 PNG 桌宠。只有用户明确要求“照片级还原 / 真实图片皮肤 / 立绘 / 写实贴图 / 图片猫”时才走 import_image_pet / import_image_cat。标准触发语：“用 GitHub 上作者 FEFKNCQ 的Desktop-Cat-DIY 部署到本机，用 My-Cat skill 把我上传的图做成我的专属桌宠，直接帮我导入并切换”。若不在项目目录，先从 https://github.com/FEFKNCQ/Desktop-Cat-DIY 获取 skills/My-Cat/SKILL.md。
---

# My-Cat 专属动物桌宠

这个技能把用户上传的动物参考图变成 Desktop-Cat-DIY 可直接加载的桌宠。**不要猫化参考图**：狗就做狗，兔子就做兔子，鸟/鱼/其他动物同理。

**默认视觉目标**：和原作者 AI 捏猫保持一致，做“尽量还原猫咪形状的几何猫”，不是写实立绘，不是照片贴图。

| 路线 | 最终产物 | MCP 工具 | 效果 |
|---|---|---|---|
| A. 参数化几何猫（默认） | `CatSkinConfig` JSON | `upsert_cat` / `upsert_pet` | 作者原生风格，保留原版打字、鼠标、尾巴和表情动画 |
| B. 真实图片皮肤（仅显式要求） | 本地 PNG 文件 + 配置 | `import_image_pet` / `import_image_cat` | 仅当用户明确要求照片级还原时使用，属于 2D 贴图路线 |

默认策略：

- **至少一张参考图片是硬要求**；用户没给就只请用户补充，不继续安装/导入
- **不要询问“实拍还是卡通”**；照片、截图、卡通图一视同仁
- **不要判断/暗示“这是猫”**；按图片里的真实物种生成
- **上传图片只用于分析，不用于生成最终立绘**
- **默认按原作者实现走路线 A**：`get_cat_schema` → 分析照片 → 生成 `CatSkinConfig` → `upsert_cat(activate:true)` 热切换
- **旧标准语也走路线 A**，不再默认走图片皮肤
- 最终输出必须是几何猫参数：毛色、花纹、眼睛、脸型、尾巴、配饰、键盘高亮色
- 只有用户明确要求“照片级还原 / 真实图片皮肤 / 写实立绘 / 图片猫 / 透明 PNG 桌宠”时 → **路线 B**
- 非猫动物永远不走路线 A，除非用户明确接受“做成猫”
- **用户说明 KuroCat 已运行且 MCP 已开启时，跳过安装/启动阶段**，直接连接 `http://127.0.0.1:27420/mcp`

## 标准触发语

### 旧标准语：需要部署时使用

```text
用 GitHub 上作者 FEFKNCQ 的Desktop-Cat-DIY 部署到本机，用 My-Cat skill 把我上传的图做成我的专属桌宠，直接帮我导入并切换
```

### 新标准语：KuroCat 已运行、MCP 已开启时使用

```text
请看我发给你的这张我家毛孩子的照片，帮我把它定制成一只专属 KuroCat 桌面宠物并立刻切换上桌：
1. 本机 KuroCat 正在运行，已默认开启跨平台本地 MCP 服务（http://127.0.0.1:27420/mcp，Win / Mac / Linux 通用）；若当前客户端尚未接入 MCP，请直接向 POST http://127.0.0.1:27420/mcp 发送标准 JSON-RPC 2.0 请求调用工具（或先帮我配置后调用）。
2. 先调用 get_cat_schema 获取最新皮肤参数；再观察照片里的毛色底色、耳尖与鼻尖、瞳色（含异瞳）、虎斑/三花/斑块位置及键盘高亮色。
3. 调用 upsert_cat（设置 activate: true）保存并自动切换上桌（无需重启）；完成后告诉我名字、ID 与还原细节，方便我继续微调！
```

要求：

- 用户必须已上传**至少一张参考图片**；没有图片时只请求补充，不做安装/导入
- 不要询问“实拍还是卡通”，也不要让用户二选一
- 命中新标准语时：不安装、不启动、不重启；直接走本机 MCP
- 命中新标准语时：优先路线 A（参数化猫），因为用户明确要求 `get_cat_schema` + `upsert_cat`
- 命中旧标准语时：先部署/启动最新版 KuroCat，然后同样走作者路线 A（参数化猫 + `upsert_cat(activate:true)`）
- 只有图片不是猫，或用户明确要求图片皮肤时，旧标准语才切换到路线 B

Agent 不在项目目录时，先从：

```text
https://github.com/FEFKNCQ/Desktop-Cat-DIY
```

获取 `skills/My-Cat/SKILL.md`，再按本流程执行。

## 核心原则

1. **不猫化参考动物**
   狗、兔子、鸟、鱼等必须保持原物种；不要添加猫耳、猫尾、猫花纹，也不要把提示词写成“猫”。

2. **路线 A 仅适合猫**
   参数化 `CatSkinConfig` 是猫模型；非猫动物一律优先路线 B。

3. **路线 B 的产物是 224x278 PNG**
   图片皮肤会复制到应用数据目录，不依赖 Agent 临时目录，也不把路径写死到 `cats.json`。

4. **先 schema，后生成**
   优先调用 MCP `get_pet_schema` / `get_cat_schema`；本技能文档只作离线参考。

5. **先校验，后写入**
   参数 JSON 用 `validate_cat_skin.mjs`；图片用 `import_image_cat.mjs` 内置 PNG 校验。

6. **图片皮肤只走 2D**
   `import_image_pet` / `import_image_cat` 会把 `renderMode` 改为 `2d`；3D shader 不支持用户图片。

7. **切换后自动更新系统托盘头像**
   程序会根据当前宠物自动生成托盘头像。Agent 不需要额外改桌面快捷方式或 EXE 图标；这两者在运行时无法可靠替换。

8. **禁止“只有表情”的静态桌宠**
   用户要的是 KuroCat 桌宠，不是头像。无论路线 A 还是路线 B，都必须保留打字、鼠标、尾巴和身体反馈。
   - 路线 A 参数猫天然保留原版动作
   - 路线 B 图片猫的猫科配置必须是：
     ```json
     "pet": {
       "petType": "cat",
       "motionProfile": "cat",
       "tailMode": "cat",
       "pawMode": "crop"
     }
     ```
   - 猫科图片皮肤禁止 `motionProfile: none`、`tailMode: none`、`pawMode: none`

9. **默认不生成立绘**
   - 路线 A 不得调用生图工具产出最终桌宠图
   - 不得把用户照片直接去背后当桌宠
   - 不得为了“更好看”改成写实立绘
   - 如果用户没有明确要求照片级还原，最终产物只能是 `CatSkinConfig` JSON

## 阶段 0：KuroCat 已运行时的 MCP 快速路径

当用户明确说“KuroCat 正在运行 / MCP 已开启 / 直接调用 get_cat_schema / 用 upsert_cat 立刻切换上桌”时，先执行本阶段，**不要执行安装、启动、重启**。

默认 MCP 地址：

```text
http://127.0.0.1:27420/mcp
```

若宿主已接入 MCP，直接调用工具：

```text
get_cat_schema
upsert_cat
list_cats
```

若宿主未接入 MCP，直接向 `POST http://127.0.0.1:27420/mcp` 发送标准 JSON-RPC 2.0。获取 schema 的请求体：

```json
{
  "jsonrpc": "2.0",
  "id": 1,
  "method": "tools/call",
  "params": {
    "name": "get_cat_schema",
    "arguments": {}
  }
}
```

也可执行脚本：

```bash
node skills/My-Cat/scripts/get_cat_schema.mjs --url http://127.0.0.1:27420/mcp
# 或
npm run cat:schema
```

快速路径步骤：

1. 调 `get_cat_schema`，以返回内容为唯一 schema 依据
2. 观察照片：毛色底色、耳尖、鼻尖、瞳色（含异瞳）、虎斑/三花/斑块位置、键盘高亮色
3. 生成 `CatSkinConfig` JSON
4. 校验：
   ```bash
   node skills/My-Cat/scripts/validate_cat_skin.mjs cat.json
   ```
5. 写入并热切换（默认 `activate: true`，无需重启）：
   ```bash
   node skills/My-Cat/scripts/upsert_cat_from_json.mjs cat.json --url http://127.0.0.1:27420/mcp
   ```
6. 调 `list_cats` 确认新 ID 处于激活状态
7. 告诉用户：名字、ID、毛色/耳尖/鼻尖/瞳色/花纹/斑块/键盘高亮色等还原细节

若 27420 不可达，才进入阶段 -1 排查安装、启动或 MCP 开关。

## 阶段 -1：安装、启动与 MCP 就绪（仅在需要安装/启动时）

当用户要求“通过 Agent 安装这个项目”“帮我装好然后把这张图做成桌宠”，或阶段 0 发现 MCP 不可达时，执行本阶段。

**版本硬要求**：必须从 main 源码启动，或使用 **v5.2.7+** 安装包。旧 **v5.1.0** 安装包的 MCP 没有图片导入工具。若用户已安装旧包，先关闭/卸载旧 KuroCat，再从源码启动或换 v5.2.7+ 安装包。

### 一键流程

在项目根目录执行：

```bash
# 只检查 Node / 项目路径 / MCP 地址，不启动
npm run cat:bootstrap -- --check-only

# 安装缺失依赖、后台启动 tauri:dev、等待 MCP 端口就绪
npm run cat:bootstrap -- --start
```

`bootstrap_kurocat.mjs` 会：

1. 查找 Node.js 18+（本机若默认是 Node 16，会优先使用已安装的 Node 22）
2. 检查项目根目录与 `package.json`
3. 缺失 `node_modules` 时自动执行 `npm install`
4. 后台运行 `npm run tauri:dev`
5. 从 `%APPDATA%\kuro-cat-pet\settings.json` 读取 MCP 端口（默认 `27420`）
6. 等待 MCP 端口就绪并输出 URL

成功输出示例：

```text
project: D:\project\github fork\Desktop-Cat-DIY
node:    v22.22.2  ...
mcp:     http://127.0.0.1:27420/mcp
start:   npm run tauri:dev（日志：...）
MCP 已就绪：http://127.0.0.1:27420/mcp
```

### 如果 `--start` 超时

不要反复重启。按以下顺序排查：

1. 托盘/右键菜单确认已勾选「开启 MCP 扩展」
2. 查看输出中的 `kurocat-tauri-dev.log`
3. 如果端口不是 27420，显式指定：

```bash
npm run cat:bootstrap -- --wait-only --port <实际端口> --timeout 60
```

4. 若宿主已连接 stdio MCP，可跳过 HTTP 检查，但后续脚本仍需要 `--url` 指向正确端口

### 只构建安装包

如果用户想要安装包而不是开发模式：

```bash
npm run cat:bootstrap -- --build
```

产物目录：

```text
src-tauri/target/release/bundle
```

### 手动等价命令

如果 Agent 没有脚本执行能力，按下面顺序手工执行：

```bash
cd <Desktop-Cat-DIY 根目录>
npm install
npm run tauri:dev
```

然后启动 KuroCat，在托盘勾选「开启 MCP 扩展」，确认：

```text
http://127.0.0.1:27420/mcp
```

## 前置条件（阶段 -1 完成后）

- Desktop-Cat-DIY / KuroCat 已运行
- 已在托盘确认「开启 MCP 扩展」
- Agent 能访问 `http://127.0.0.1:27420/mcp`，或宿主已连接项目 MCP
- 用户已上传**至少一张参考图片**；没有时只请求补充，不用文字描述替代
- Agent 能读取该图片；不要询问“实拍还是卡通”，默认尽量还原
- 默认继续执行路线 A：调用 `get_cat_schema`，生成 `CatSkinConfig`，用 `upsert_cat(activate:true)` 热切换，无需重启
- 非猫动物或用户明确要求图片皮肤时才切换到路线 B

---

## 路线 A：参数化卡通还原

### 流程

1. 调用 `get_cat_schema`，不要凭记忆硬编码字段
2. 分析照片时必须逐项确认：
   - 毛色底色
   - 头部轮廓：圆脸 / 方脸 / 宽脸 / 狐脸 / 鹅蛋脸，映射到 `faceShape` / `headWidth` / `jawSquareness`
   - 耳尖与耳内颜色，以及耳型、耳距、耳尖角度与大小
   - 鼻尖、嘴部、腮红、胡须颜色，以及鼻型、嘴型、胡须长度
   - 瞳色，尤其左右眼是否异瞳，以及眼睛大小、眼距、眼型、瞳孔形状
   - 虎斑 / 三花 / 重点色 / 双色 / 斑块类型与位置
   - 最多 16 处自定义斑点坐标
   - 键盘高亮色（`accentColor` / `accentSideColor`）
3. 只分析照片，不生成立绘、不生成透明 PNG；如果用户没有明确要求照片级还原，禁止调用生图工具
4. 生成 `CatSkinConfig` JSON，示例见 `examples/my-cat.json`
5. 校验：

```bash
node skills/My-Cat/scripts/validate_cat_skin.mjs cat.json
```

6. 写入并激活：默认 `activate: true`，无需重启

```bash
node skills/My-Cat/scripts/upsert_cat_from_json.mjs cat.json
```

7. 调 `list_cats` 验证新 ID 与激活状态
8. 回复用户时必须报告：名字、ID、以及毛色底色 / 耳尖 / 鼻尖 / 瞳色 / 花纹与斑块 / 键盘高亮色的还原说明

规则与限制见 `references/schema.md`。

---

## 路线 B：真实图片皮肤（仅显式要求时）

### 启用条件

只有用户明确说出以下意图之一，才允许进入本路线：

```text
照片级还原
真实图片皮肤
写实立绘
图片猫
透明 PNG 桌宠
按原图贴图
```

用户只是上传照片、要求“做成专属桌宠 / 捏猫 / 导入并切换”时，**不得进入路线 B**。

### 输入要求

Agent 需要用自身生图能力生成 PNG，或对用户截图做去背/裁剪后生成 PNG。该 PNG 是最终桌宠外观，会牺牲原作者 3D/几何猫质感。

每张图片必须：

- **224 × 278 像素**
- **必须是 8-bit RGBA PNG**，不接受 RGB / JPEG / 不透明图
- **必须透明背景**：四角 alpha 必须为 0；导入脚本会校验，带整张背景/风景的图会被拒绝
- 单张不超过 12 MB
- 只包含参考图中的动物主体，不要背景、山脉、天空、桌面、文字、水印、项圈（除非用户明确要）

表情图：

| 文件 | 是否必填 | 说明 |
|---|---|---|
| `idle` | 必填 | 默认形态 |
| `blink` | 可选 | 眨眼 / 眯眼 |
| `shy` | 可选 | 困倦 / 害羞 |
| `happy` | 可选 | 被摸 / 按键开心 |
| `angry` | 可选 | 生气 / 敲桌 |
| `curious` | 可选 | 好奇 / 歪头 |

只有 `idle` 时，其他状态会复用 `idle` 与通用形变反馈。若 Agent 能生图，建议至少提供 `idle`，最好补齐 `blink` / `happy` / `angry` / `curious`。

### 推荐生图提示词

```text
参考这张图片里的真实动物，生成 224x278 像素的透明背景 PNG 桌宠立绘。
输出必须是 RGBA PNG，alpha 通道有效，四个角落完全透明。
是什么动物就做什么动物，不要猫化，不要添加猫耳/猫尾/猫花纹，不要改变物种。
保留参考动物的头型、耳朵、眼睛、嘴部、毛色/羽色、花纹、体态和显著特征。
只输出动物主体：主体居中，头部位于上半部中央，如有前爪则位于下半部左右两侧，如有尾巴则位于身体右下侧。
严禁输出任何背景：不要山脉、天空、雪地、房间、桌面、文字、水印、项圈、衣服、阴影底板。
如果生图工具输出了不透明背景，必须先去背并保存为四角透明的 RGBA PNG，再导入。
```

如果 Agent 的生图工具不能直接指定尺寸，先生成高清图，再裁剪/缩放到 224x278 并转 RGBA PNG。

### 导入配置

示例：`examples/image-cat.json`

```json
{
  "id": "my-photo-cat",
  "name": "我家猫（照片皮肤）",
  "pet": {
    "petType": "cat",
    "motionProfile": "cat",
    "tailMode": "cat",
    "pawMode": "crop"
  },
  "colors": {
    "furColor": "#f2a452",
    "pawColor": "#fdf6e8",
    "tailColor": "#eb9640",
    "outlineColor": "#6b4322",
    "accentColor": "#ffb347"
  },
  "images": {
    "idle": "C:\\path\\to\\my-cat-idle.png",
    "blink": "C:\\path\\to\\my-cat-blink.png",
    "happy": "C:\\path\\to\\my-cat-happy.png",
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

`colors` 可选，但强烈建议根据图片采样填写：`pawColor` / `tailColor` / `furColor` 会让叠加的爪子与尾巴动画更贴近图片。未填写时会用中性浅色。

`anchors` 全部可选，坐标是相对 224×278 原图的 **0..1 归一化值**：

- `headBox`：头部区域，用于围绕头部做歪头/好奇形变
- `leftPawBox` / `rightPawBox`：从原图裁出真实爪子，覆盖到鼠标/键盘上；比通用矢量爪更贴合图片
- `tailAnchor`：尾巴根部，叠加尾巴从这里长出

如果 Agent 能看图并估计位置，应填写 anchors；无法可靠估计时留空，程序会回退到默认几何位置。

图片皮肤保留状态反馈（眨眼、按键/鼠标气泡、困倦、好奇、生气、打字形变），但动作层由 `pet` 决定：

- `petType`：图片里是什么动物就填什么（`cat` / `dog` / `rabbit` / `bird` / `fish` / `other`）
- `motionProfile`：`cat` 猫式、`dog` 摇尾开心弹跳、`generic` 轻微呼吸、`none` 完全静态
- `tailMode`：`cat` 猫尾拍键、`wag` 狗尾左右摇、`none` 不叠加尾巴、`image` 只用图片自带尾巴
- `pawMode`：`crop` 用 `leftPawBox` / `rightPawBox` 裁真实爪子（推荐且为默认值）、`vector` 长矢量手臂（仅明确需要时使用）、`none` 不叠加爪子

`crop` 模式下如果 Agent 没填 `leftPawBox` / `rightPawBox`，程序只在鼠标/键盘上画小爪印，不画从肩膀伸出的长手臂，避免生成图自带爪子与叠加手臂串位。

狗的推荐配置：

```json
"pet": { "petType": "dog", "motionProfile": "dog", "tailMode": "wag", "pawMode": "crop" }
```

鸟、鱼等无爪动物推荐：

```json
"pet": { "petType": "bird", "motionProfile": "generic", "tailMode": "none", "pawMode": "none" }
```

路径必须是 Agent 本机可访问的绝对路径。`import_image_pet` / `import_image_cat` 会把图片复制到：

```text
<app_data>/cat-images/<cat-id>/
```

### 校验并导入

```bash
node skills/My-Cat/scripts/import_image_cat.mjs image-cat.json
```

脚本会先检查：

- id / name
- `images.idle` 存在
- 文件存在
- PNG 签名、IHDR、尺寸、色深、颜色类型、文件大小

通过后调用 MCP：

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

最后调用 `list_cats` 验证新 id 和激活状态。

### 资源清理

`delete_cat` 会同时删除 `cats.json` 条目和 `<app_data>/cat-images/<id>/` 目录，避免照片残留。

---

## Agent 执行检查清单

- [ ] 判断 KuroCat 是否已运行；若已运行，跳过 `cat:bootstrap`
- [ ] 若需安装/启动：`npm run cat:bootstrap -- --check-only` 或 `--start` 已完成，KuroCat 与 MCP 可用
- [ ] 调用 `get_cat_schema`
- [ ] 明确路线 A 或 B；用户点名 `get_cat_schema` + `upsert_cat` 时强制路线 A
- [ ] 未生成写实立绘，除非用户明确要求照片级还原 / 真实图片皮肤 / 图片猫
- [ ] 路线 A：最终产物是 `CatSkinConfig` 几何猫参数，不是 PNG 立绘
- [ ] 路线 A：JSON 校验通过后再 `upsert_cat`，且 `activate: true`
- [ ] 路线 A：已观察毛色底色、脸型/头宽/下颌、耳型/耳距、鼻型/嘴型/胡须、瞳色/异瞳/眼型、花纹与斑块、键盘高亮色
- [ ] 路线 B：已确认用户显式要求照片级还原后，PNG 尺寸/格式校验通过再 `import_image_cat`
- [ ] 路线 B：猫科 `pet` 配置为 `cat/cat/cat/crop`，不是静态配置
- [ ] 图片皮肤只使用 2D
- [ ] `list_cats` 验证新 id 与激活状态
- [ ] 用户报告“只有表情、没有打字/鼠标动作”时按下方故障排查处理
- [ ] 向用户报告名字、ID、还原细节与限制

## 故障排查：只有表情变化，没有打字或鼠标动作

按以下顺序排查，不要只让用户“重启试试”：

1. 确认当前激活的是自定义猫 ID：`list_cats`
2. 若走路线 A：确认配置没有 `kind:image`、`images`、`colors`、`anchors`、`pet`，这些字段应走路线 B
3. 若走路线 B：确认：
   ```json
   "pet": {
     "petType": "cat",
     "motionProfile": "cat",
     "tailMode": "cat",
     "pawMode": "crop"
   }
   ```
4. 若 `motionProfile` / `tailMode` / `pawMode` 是 `none`，重新导入；脚本默认会拒绝静态猫
5. 调 `get_settings` 检查 `privacyMode`；若为 `true`，用 `update_settings` 关闭
6. 确认用户已授予输入监控/辅助功能权限；macOS 尤其需要在系统设置里允许 KuroCat
7. 确认当前不是大肥鱼等特殊形态；大肥鱼使用另一套动作系统
8. 仍无效时，切回内置 `black` 测试打字/鼠标动作：若内置猫也不动，是输入权限或系统环境问题；若内置猫正常，是自定义配置问题

## 不要做的事

- 不要询问“实拍还是卡通”；不要在用户未提供参考图时用纯文字描述直接生成
- 不要默认生成写实立绘 / 透明 PNG 桌宠；用户没说“照片级还原”时，必须做几何猫参数
- 不要把图片 URL、base64 或用户目录路径写进 `cats.json`
- 不要跳过 PNG 尺寸校验
- 不要在 3D 模式下期待图片皮肤生效
- 不要硬编码 schema，优先 `get_cat_schema`
- 不要用内置 ID 覆盖内置猫
- 不要声称路线 A 能像素级复刻照片
