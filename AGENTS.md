# AGENTS.md — Desktop-Cat-DIY

给所有 Agent 的简短执行约定。用户无需了解项目细节，只要上传动物参考图（猫、狗、兔子、鸟、鱼、其他动物或卡通动物），并要求“做成 Desktop-Cat-DIY / KuroCat 桌宠”时，按本文件执行。**是什么动物就做什么动物，不要猫化。**

## 必读 Skill

本仓库内置 My-Cat skill：

```text
skills/My-Cat/SKILL.md
```

如果 Agent 不在仓库目录中，先从 GitHub 获取：

```text
https://github.com/FEFKNCQ/Desktop-Cat-DIY
```

读取 `skills/My-Cat/SKILL.md` 后再行动。不要凭记忆自行发明配置格式，优先调用项目 MCP 的 `get_cat_schema`。

## 标准触发语

### 旧标准语：需要部署时使用

```text
用 GitHub 上作者 FEFKNCQ 的Desktop-Cat-DIY 部署到本机，用 My-Cat skill 把我上传的图做成我的专属桌宠，直接帮我导入并切换
```

这句视为明确触发 My-Cat skill，Agent 必须执行完整流程：部署/启动 Desktop-Cat-DIY → 使用 My-Cat skill → 导入 → 切换 → 验证。

### 新标准语：KuroCat 已运行、MCP 已开启时使用

```text
请看我发给你的这张我家毛孩子的照片，帮我把它定制成一只专属 KuroCat 桌面宠物并立刻切换上桌：
1. 本机 KuroCat 正在运行，已默认开启跨平台本地 MCP 服务（http://127.0.0.1:27420/mcp，Win / Mac / Linux 通用）；若当前客户端尚未接入 MCP，请直接向 POST http://127.0.0.1:27420/mcp 发送标准 JSON-RPC 2.0 请求调用工具（或先帮我配置后调用）。
2. 先调用 get_cat_schema 获取最新皮肤参数；再观察照片里的毛色底色、耳尖与鼻尖、瞳色（含异瞳）、虎斑/三花/斑块位置及键盘高亮色。
3. 调用 upsert_cat（设置 activate: true）保存并自动切换上桌（无需重启）；完成后告诉我名字、ID 与还原细节，方便我继续微调！
```

要求：

- 用户必须提供**至少一张参考图片**（照片、截图、卡通图均可）
- **不要询问用户图片是实拍还是卡通**，也不要因此停下
- **不要猫化**：狗就是狗，兔子就是兔子，其他动物同理
- 命中新标准语时：跳过安装/启动/重启，直接连 `http://127.0.0.1:27420/mcp`
- 命中新标准语时：强制路线 A（参数化猫），因为用户明确要求 `get_cat_schema` + `upsert_cat`
- 默认旧标准语也走作者路线 A；先部署/启动最新版 KuroCat，再 `get_cat_schema` → `upsert_cat(activate:true)` 热切换
- 非猫动物或用户明确要求图片皮肤时才走路线 B

## 标准流程

1. 读取 `skills/My-Cat/SKILL.md`
2. 判断 KuroCat 是否已运行且 MCP 可达：
   - 若用户明确说“KuroCat 正在运行 / MCP 已开启 / 直接调用工具”：先试 `npm run cat:schema` 或 POST `http://127.0.0.1:27420/mcp` 调 `get_cat_schema`，成功后跳过安装/启动
   - 若 MCP 不可达，再安装/启动（必须从 main 源码构建，或使用 v5.2.8+ 安装包；**v5.1.0 旧包的 MCP 没有图片导入工具**）：
     ```bash
     npm run cat:bootstrap -- --check-only
     npm run cat:bootstrap -- --start
     ```
   - 如果用户已经安装了旧包，先卸载/关闭旧 KuroCat，再用 main 源码启动，或改用 v5.2.8+ 安装包
3. 如果 MCP 端口未就绪，提示用户在托盘勾选「开启 MCP 扩展」，不要反复重启
4. 检查参考图片：
   - 没有图片：请用户至少上传一张，不继续安装/导入
   - 有至少一张：不要追问“实拍还是卡通”，默认尽量还原参考图
   - 识别图片里的动物种类；不要强制按猫处理
   - 默认走作者路线 A（参数化几何猫）；照片只用于分析，不用于生成立绘
   - 只有用户明确要求“照片级还原 / 真实图片皮肤 / 写实立绘 / 图片猫 / 透明 PNG 桌宠”时才走路线 B
5. 参数化几何猫路线（仅猫，默认）：
   - 调用 `get_cat_schema`
   - 分析毛色、脸型/头宽/下颌、耳型/耳距、鼻型/嘴型/胡须、瞳色/异瞳/眼型、花纹/斑块、键盘高亮色
   - 将照片形状差异映射到上游几何字段：`faceShape` / `headWidth` / `jawSquareness` / `earShape` / `eyeScale` / `noseShape` / `mouthShape` / `whiskerLength` 等
   - 生成 `CatSkinConfig` JSON，不生成透明 PNG 或写实立绘
   - `npm run cat:validate -- cat.json`
   - `npm run cat:upsert -- cat.json`
6. 图片皮肤路线（仅在用户显式要求照片级还原时）：
   - 生成或处理为 **224×278、8-bit RGBA PNG、透明背景**
   - 生图提示词必须写明“不要猫化，是什么动物就做什么动物”
   - 至少生成 `idle`，可选 `blink` / `shy` / `happy` / `angry` / `curious`
   - 根据动物填写 `pet.petType` / `motionProfile` / `tailMode` / `pawMode`；猫用 `cat/cat/cat/crop`，狗用 `dog/dog/wag/crop`，鸟鱼等用 `generic/none/none`
   - 写 `image-cat.json` 或 `image-dog.json`
   - `npm run cat:import-image -- image-cat.json`
7. 调用 MCP `list_pets` / `list_cats` 验证新 ID 与激活状态
8. 确认切换成功后向用户报告：桌宠名称、ID、使用路线、是否切换成功。系统托盘头像会由程序自动生成并切换，Agent 不需要额外调用图标命令；桌面快捷方式和 EXE 图标不会随运行时改变

## 约束

- 参考图片至少一张；不足时只请求补充图片，不要询问“实拍还是卡通”
- 默认按“尽量还原参考图”处理，不因为图片风格是实拍或卡通而改变流程
- 桌宠必须保留打字、鼠标、尾巴和身体动作；不能只做表情包
- 默认视觉目标是原作者风格的几何猫；上传照片只用于参数分析，不生成写实立绘或透明 PNG 桌宠
- 用户点名 `get_cat_schema` + `upsert_cat` 时，强制路线 A，且 `activate: true`，无需重启
- 不允许把非猫动物猫化；禁止添加参考图不存在的猫耳、猫尾、猫花纹
- Agent 必须能操作本机并访问本地文件，否则只能给出命令，不能声称已安装/切换
- 不要修改与本任务无关的仓库
- 不要把图片 URL、base64 或临时路径写进 `cats.json`
- 图片皮肤只走 2D 渲染
- 删除猫时走项目已有 `delete_cat` 流程，会同步清理图片目录
- 涉及把用户照片上传到外部生图服务时，先获得用户同意
