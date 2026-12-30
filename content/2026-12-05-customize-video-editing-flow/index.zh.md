---
title: 听说AI不能剪Links的视频，那它能剪我的吗？
date: 2026-12-27
# Remove this alias before publishing an English `index.md` (prevents URL path collision)
aliases:
  - /customize-video-editing-flow/
taxonomies:
  tags: [ ai, video, travel ]
---

我喜欢户外旅行，但我更喜欢能睡懒觉，能洗热水澡。所以很多时候我会窝在沙发里，羡慕 [Links](https://www.youtube.com/@linksphotograph)、[Yan](https://www.youtube.com/@littlechineseeverywhere)、[Magic Carpet](https://www.youtube.com/@SailingMagicCarpet)。他们怎么能去这么有意思的地方，也能把故事讲得这么好。他们需要花多少精力？我能不能也接近他们一点呢？

<!-- more -->
今年7月我去了冰岛，而且直奔高地的五日徒步线路。我从--可能是这个星球上独一无二的--地貌上带回了不少视频素材。那我能讲怎么样的故事呢？

{{ <frame src="landmannalaugar-rhyolite-trail.jpg" alt="冰岛兰曼高地彩色流纹岩山脉、残雪、翠绿小湖与山坡上的之字形徒步小径" caption="冰岛高地兰曼(Landmannalaugar)的彩色流纹岩山脉与之字形徒步小径(Nikon D750)" width={1600} height={1068} wide={true} loading="eager" /> }}

我喜欢的创作者，作品无一例外都有很强的故事线、多样的镜头（特指无人机视角），还有恰到好处的剪辑（一看就很花功夫）。

很可惜这几样我都不满足。我的旅行也有不少故事，但大部分都发生在没开机的时候，比如山屋里；真要编成一个完整故事再用视频讲出来，既超出了我的精力，也超出了我的能力。

但是这是一个好的时代，没拍到的故事和无人机 AI 变不出来，但 AI agent 至少帮我跨越最磨人的剪辑门槛。我起码能先交付一个剪辑完的视频了，至于质量嘛，那就只能尽力而为啦。

{{ <video_card url="https://www.bilibili.com/video/BV19GCozkEEx/" title="Laugavegur 2026.7（精彩全收录）" thumb="video-cover-laugavegur-full.jpg" desc="全程由 Antigravity + Neon 剪辑的 5 天冰岛高地徒步全收录，还意外撞上 Laugavegur Ultra Marathon。" duration="22:41" platform="Bilibili" cta="前往 B 站观看" /> }}

> **B 站视频简介：** 2026/7月我们去了冰岛，直奔Laugavegur徒步。意外之喜还遇上了一年一度的Laugavegur Ultra Marathon。5个月后美景还是念念不忘，于是有了这个精彩片段全收录。2026的当下，只要会说中文就能剪视频，真是个好的时代啊！ 区区3M(non-cached) token，全程antigravity操作。谢谢朋友推荐trail，并一路帮我记录素材。也感谢Neon，qwen和whisper的大力帮助！

以上视频全程在 AI Agent 工具 Antigravity 里完成，底层用的是颇受互联网好评的 Neon 模型（以下简称 Neon），总共聊了 172 轮对话，花了 8 个工作日晚上。
其实我本来预期我会打开iMovie拼接一下Neon的产出，但Neon没有给我机会。
Neon用Python编程完成了片段串联，用命令行视频处理工具 FFmpeg 完成了所有的音频，调色和视频渲染。
整个过程让人心情愉悦的同时，也不乏小插曲和几次堪称惊艳的时刻。不过在聊它怎么把活全包了之前，得先交代一下这堆素材是怎么在我手里拖了四个月的。

## 旅行回来4个月后我终于看完了所有素材

事实上这次的徒步过程中，运动相机（Action Pro）全程固定在了朋友的背包上，所以我对于视频素材里录制了什么内容几乎一无所知。
所有素材加起来 300 分钟，我断断续续看了 4 个月才看完，顺手把 69GB 粗剪砍到了 22GB。
说实话这是最漫长的一段过程。后来回溯时想到，我直接让Neon去处理69GB的视频，它一定做的了。
但另一方面也庆幸正是我自己做了人工的阅片，后来 Neon 犯傻漏掉几个精彩片段时，我才能及时发现叫停，不浪费朋友一路辛苦拍的素材。

### 一些完败给Neon的尝试

我看完所有徒步第一天的素材以后，就曾尝试着自己动手用iMovie剪辑一版。过程中我也是大量使用了Gemini帮我做背景音乐，和设计主要的长镜头。

第一天的素材有点先天硬伤：一到风景好的路段，我们就兴奋得来回转圈（情绪拉满），代价是画面里全是甩镜和遮挡。
用鼠标拖动来选择稳定的片段既不精确，也很容易误操作。iMovie的“过场动画”和“字幕”功能也完全不好用。
那天我休假“全职在家”剪视频一天，但进度可怜，耐心也很快耗尽。睡前潦草收尾了一个版本:

{{ <video_card url="https://www.bilibili.com/video/BV1VWph6qEDy/" title="Laugavegur Day1（手动 iMovie 版）" thumb="video-cover-imovie-day1.jpg" desc="前期自己动手用 iMovie + Gemini B-roll 剪的第一天尝试，用来和 Neon 成品做反面教材对比。" duration="5:45" platform="Bilibili" cta="前往 B 站观看" /> }}

观感上很多片段都有很强的眩晕感...效果我觉得完败于Neon的作品。

## 价格敏感型视频工作流

Neon的出现拯救了我的“工作”。队友说 ***“感谢Neon,让我把5年才能剪完的视频，5个月就完成了”*** —— 真的一点也不假。

虽说如此，但总共22GB的素材，如果直接让Neon看，我觉得我的钱包（主要是上传带宽）可能撑不住。
于是我引入了朴素的省钱设计：给 Neon 配了两个本地小模型 `whisper/large-v3-turbo` 和 `Qwen 3.5 9B Q4_K_M`（*Qwen3.5 本身没有视频输入支持，这里指输入采样自视频中的图像*，以下简称 Whisper 和 Qwen3.5）。
它们分别负责把音频和画面“消化”成文字，这样 Neon 只需要处理文本，我就不用太担心带宽和隐私的问题。
两者同时跑起来，刚好塞进我那张 12GB 显存的 RX 7700XT。

光看懂画面里拍了什么还不够，镜头本身稳不稳、能不能用同样关键。
有了前面手动剪片剪出“眩晕感”的前车之鉴，我明确要求 Neon 把镜头旋转、摇镜速度太快的片段筛出来，酌情忽略。
Neon很敬业的把我的需求翻译成了一套（我看起来很完整的）稳定性的评分系统:

```mermaid
---
title: "注：本图由 AI 总结生成，请谨慎阅读"
---
flowchart TD
    V["原始视频 (4K / 1080p)"] --> S1["1. 降采样 + 光流块匹配：scale=480:-2, vidstabdetect (fileformat=ascii)"]
    S1 -.- M1["性能：480p 上跑块匹配，10s 4K 素材仅需 ~1.5s CPU / 150MB 内存"]:::note
    S1 --> TRF["输出 transforms.trf：每帧几十个局部运动块 (LM dx dy x y)"]
    TRF --> LT{"2. 该帧有效匹配块数 < 3 ?"}
    LT -- "是" --> LTF["标为低纹理帧 (is_low_tex=1)：大雾 / 纯雪 / 白屏，运动置 0"]
    LT -- "否" --> MED["3. 鲁棒平移估计：对所有块 (dx, dy) 取中位数 (mdx, mdy)"]
    MED -.- M2["原理：背景占画面绝大多数，中位数天然剔除前景行人/流水干扰"]:::note
    MED --> ROLL["4. 翻滚角估计：去平移后算 2D 叉积 (-ry*Δx + rx*Δy)/r² 取中位数 mda"]
    ROLL -.- M3["原理：免去重型矩阵分解；跳过中心区 r²<=400 防止除零放大噪点"]:::note
    LTF --> SPLIT["5. 0.5秒滑窗高低频分离：把有意运镜与无意手抖拆开"]
    ROLL --> SPLIT
    SPLIT --> LOW["低频平滑趋势 (sx, sy) -> 摇镜速度 pan_pct_w_s (%画宽/秒)"]
    SPLIT --> HIGH["高频残差 (mdx-sx, mdy-sy) -> 手抖幅度 jitter_pct_h (%画高)"]
    SPLIT --> ANG["角速度 abs(deg(mda)) * fps -> 翻滚速度 roll_deg_s (度/秒)"]
    LOW --> BIN["6. 2.0秒分桶汇总：RMS 抖动 / RMS 翻滚 / 中位摇镜 / 低纹理占比"]
    HIGH --> BIN
    ANG --> BIN
    BIN --> CLS["7. 阈值分类：shaky (抖>=0.65 或 滚>=10) / fast_pan (>=14) / slow_pan (>=5) / steady"]
    CLS --> OUT["8. 合并相邻同类段 -> 输出 segments 与 usable_steady_s (steady + slow_pan)"]

    classDef note fill:#64748b10,stroke:#64748b66,stroke-width:1px,stroke-dasharray:4 3
```

***每一个视频片段经过稳定性评分的输出:***
```jsonc
{
  "id": "VID_013",           // 视频素材唯一编号
  "duration_s": 7.397,       // 素材总时长（秒）
  "regime": "steady",        // 整段视频的主体运镜类型（steady = 稳定）
  "usable_steady_s": 5.37,   // 实际可用的稳定时长（steady + slow_pan）
  "segments": [              // 按 2 秒窗口切分的运镜分段
    {
      "start_s": 0.0,
      "end_s": 2.0,
      "jitter_pct_h": 0.28,  // 手抖幅度：高频抖动占画面高度的百分比
      "pan_pct_w_s": 24.97,  // 摇镜速度（pan = 镜头横向/纵向扫动）：每秒扫过 24.97% 画面宽度
      "regime": "fast_pan"   // 判定为快速甩镜（>= 14%/s，观感容易眩晕）
    },
    {
      "start_s": 2.0,
      "end_s": 7.37,
      "jitter_pct_h": 0.033, // 几乎无手抖
      "pan_pct_w_s": 0.0,    // 镜头基本静止，无摇动
      "regime": "steady"     // 判定为稳定可用镜头
    }
  ]
}
```

之后Neon选片的稳定性都挺高的，所以我推测这个打分系统是有存在的价值。
当然也碰到了不够完美的地方：表象是Neon过于保守，错杀了好几个精彩的小切片（幸亏我有花4个月看过所有的素材才抓到）。

跟Neon回溯原因的时候，它承认是它偷懒了，只看了整段视频的汇总评价（如上图顶层的`"regime"`），而没有进一步分析每一个切片（上图`"segments"`）的分数。
如果再从头来设计的话，我会让Neon不要在输出的格式化数据中保留整段汇总的分数。的确没啥意义，只会让Neon偷懒。

----

视频中的音频部分是 Neon 指挥本地 Whisper 转成文字的。
或许是因为有说话声的片段“信息量更大”，也或许它跟我一样觉得现场声的沉浸感很珍贵，选片时 Neon 出现了**很强的有声素材偏见**，把不少安静但画面极好的空镜直接跳过了。

遇到几段画面很好、但现场全是我们在闲聊的素材，Neon 会自己从别的片段里找纯净自然声来盖掉原声。
可惜它挑自然声翻车了好几次：本该安静的环境音里混进我们的脚步声，或者把水声硬塞进该刮风的画面里。
事后 Neon 反思得很干脆：都怪本地 Whisper 质量太差，才害它犯错（拿一个语音转写模型去分辨风声、水声还是脚步声，其实本来就有点强人所难）。

----

人整理素材时，很自然会靠文件夹或标签按时间和空间归类。
机器的路子则更偏工程——在我完全没给提示的情况下，Neon 自己选择用 GPS 来串联信息。
因为大部分视频和照片都没有 GPS 信息，Neon 把所有素材按拍摄时间映射到了我们 5 天徒步的 GPX 轨迹（带时间戳的 GPS 路线文件）里。
再结合我给Neon的文字提示中出现的山峰、山屋等地标，素材的位置就能对得上了。

{{ <frame src="gpx-map-interpolation-illustration.jpg" alt="真实 GPX 轨迹将无 GPS 的 Nikon D750 照片按时间戳钉回地图的示意图" caption="用实录GPX 轨迹，把无 GPS 的单反/运动相机素材按时间戳钉回真实路线坐标（AI 基于真实轨迹生成的示意图）" width={1600} height={980} wide={true} tone="light" /> }}

说实话我本来还在构思做一个DIY的工作流，把没有位置信息的单反照片和胶片，混合进手机的照片之中；然后根据拍摄时间，并结合地标附上地理信息。
Neon已经顺手完成了70%了。

一套预处理下来，在正式开始选片剪辑之前，Neon的视角下面的素材库：
```mermaid
---
title: "注：本图由 AI 总结生成，请谨慎阅读"
---
flowchart LR
    SRC["粗剪素材库<br/>22GB"]:::source
    CAT["catalog.jsonl<br/>全量素材目录<br/>ID · 分辨率 · 帧率 · HDR · 编码"]:::hub

    SRC --> CAT
    CAT --> TR["transcripts.jsonl<br/>语音转写<br/>本地 Whisper 全量转写"]:::leaf
    CAT --> GEO["geo_matches.jsonl<br/>时空对齐<br/>GPX 经纬度 · 海拔 · 累计里程"]:::leaf
    CAT --> MOT["motion_metrics.jsonl<br/>画面稳定性<br/>2 秒分段运镜与稳定性指标"]:::leaf
    CAT --> AUD["audio_metrics.jsonl<br/>音频测绘<br/>响度 · 爆音 · 低/中/高三频段"]:::leaf

    classDef source fill:#64748b1f,stroke:#64748b,stroke-width:1.2px,stroke-dasharray:4 3
    classDef hub fill:#2f9e6e24,stroke:#2f9e6e,stroke-width:1.8px
    classDef leaf fill:#2f9e6e0d,stroke:#2f9e6e66,stroke-width:1px
```

剪辑完成的回溯中，Neon的复盘认为以上从不同维度对于素材的索引是“最值得的投入”。

### Neon进一步自发“省钱”

我想象中Neon使用本地模型理解视频内容的流程：
- *采样图片 ---> 询问Qwen3.5*

Neon**自主**优化，把视频中的多帧打包成了一个缩略图集合，一并发给本地模型去理解：
- *采样图片 ---> 生成抽帧拼图(并标注时间戳) ---> 询问Qwen3.5*

{{ <frame src="day2-longtakes-contact-sheet.jpg" alt="长镜头按时间线抽帧拼接成的多宫格缩略图" caption="Neon 自动生成的长镜头抽帧拼图(Contact Sheet)" width={1920} height={1080} wide={true} /> }}

多图打包在一起可能会影响理解的质量，但结果无从考证，这个纸面上大概~10x的成本(token)节省，我觉得是非常“令人兴奋的”。

不过最后复盘的时候，我让 Neon 评价一下 Qwen3.5 到底有多有用：它觉得本地模型只能串行处理，效率太低；换成它自己直接看抽帧拼图，反而可以一次并行读很多批次，更快而且更强（倒是很公正的评价）。所以它诚实地说，剪到中后期，精剪阶段几乎不用Qwen3.5了。

Neon的确在我的指挥下直接参与核实了所有的地标，所有的冰岛地名、地质背景和词源考据上。
唯一翻车了好几轮的，是天鹅湖小屋前的两座山：
Neon一直把很知名的黑色等腰三角形的`Illasúla`山，混淆成了另一座地标`Stórasúla`山。
直到我丢出两座山同框的图，它才分清楚。

{{ <frame src="day2-storasula-vs-illasula.jpg" alt="左侧被苔藓覆盖的Stórasúla，右侧湖边标志性的黑色等腰三角峰Illasúla" caption="左侧是被苔藓覆盖的`Stórasúla`v.s.右侧湖边是标志性的黑色等腰三角峰`Illasúla`" width={1600} height={561} wide={true} /> }}

### 程序员友好的版本控制

我们的徒步过程没有跌宕起伏的故事，更多是小的切片。文字版的徒步记录可以看队友写的游记：

{{ <link_card url="https://mp.weixin.qq.com/s/cRLrRqm3ftzsVAjVuZQsOQ" title="在冰岛的55KM" desc="The Laugavegur Trail · 队友写的文字版冰岛五日徒步游记。" source="微信公众号 · 酉时清醒" /> }}

线性的按天叙事足以。
我让 Neon 按天分作章节，为每个章节写了详尽的 Markdown 剪辑脚本，本来打算在最终渲染 1080p 前先审脚本确认细节。
最后的结果是，哪怕 Neon 把 Markdown 脚本写得再详细，我也根本没有耐心看。
我完全满足于让 Antigravity 直接渲染 720p 草稿，一边看渲染出片一边提意见。
稍微有点困扰的是，Antigravity 里只能直接预览 250 MB 以下的文件，我每个章节 4～5 分钟，好几个都超了大小限制，不得不切到别的播放器看。不过迭代效率挺高，大部分章节改 6～7 版就让**我**满意了，最多的一个章节也就改了 9 版。

虽然Markdown文件不值得一看，但我发现每个章节的python渲染代码可读性高的可怕。

```python
# 主时间轴：按顺序排好视频片段、单反照片、环境音与字幕
V_SEGS = [
    # 1. [Beat 01-02] 暴风雨过雪原、穿面罩与冲锋裤现场原声（省略 5 段）
    # ...

    # 2. [Beat 03] 地热口视频片段：用环境音盖掉原声，同时排好旁白(VO)和画面吐槽(NOTE)
    {
        "seq": "03b", "kind": "vid", "cid": "VID_050", "in_s": 5.5, "dur_s": 16.0,
        "audio": "amb", "amb_name": "amb_geothermal_steam",
        "subs": [
            (0.30,  2.95,  "VO",   "这段的火山活动非常丰富，"),
            (3.05,  8.75,  "VO",   "想到送我们去兰曼的车上，司机说整个兰曼都在火山口上，"),
            (8.85,  12.40, "VO",   "如果喷发了，hope you are a fast runner！"),
            (12.50, 15.90, "NOTE", "{\\fad(200,200)}他还说他开的是全冰岛最快的大巴，\\N但估计也跑不掉……"),
        ],
    },

    # 3. [Beat 04-06] 下山、涉水过河、洗鞋彩蛋（省略 10 段）
    # ...

    # 4. [Beat 07] 单反照片片段：切图配实录慢快门声，顺手加局部调色(grade)
    {
        "seq": "07c", "kind": "still_fade", "cid": "IMG_040", "dur_s": 7.6,
        "grade": "eq=gamma=1.06:contrast=1.02",
        "audio": "amb", "amb_name": "amb_still_velvet_air", "shutter": "slow",
        "subs": [
            (0.95, 6.35, "VO", "湖对岸那座山（Illasúla）几乎是完美的等腰三角峰，非常神奇。"),
        ],
    },
]

# 独立音轨叠加：跨片段叠一层现场原声（如队友画外音“那个是不是抹茶山呀？”）
AUDIO_SPANS = [
    {"start_seq": "04b", "start_off": 0.5, "dur_s": 3.0, "cid": "AUD_006", "in_s": 2.5},
]

# 章节渲染入口：锁定版本号(v6)、全局默认调色与快门音效，一键出片
render_chapter(
    chapter_id="ch3", version="v6",
    v_segs=V_SEGS, audio_spans=AUDIO_SPANS,
    default_grade="dji_d750_match",
    shutter_fast=SHUTTER_FAST, shutter_slow=SHUTTER_SLOW,
)
```
最后为了调整AI味很冲的字幕，我手动修改也非常方便。Markdown的设计显然是多此一举了，程序语言足矣。

除了片段脚本，另一个可读性和可回滚性都很高的例子是后面会提到的[白平衡修复](#qiang-jiu-bai-ping-heng-hui-pian)：

```python
VID_002_WB_RESCUE = (
    # 1. 转 32-bit 线性光做物理级白平衡增益(拉回暴蓝的色温)
    "zscale=t=linear:npl=100,format=gbrpf32le,"
    "colorchannelmixer=rr=1.90:gg=0.96:bb=0.52,"
    # 2. 回到 BT.709，用 RGB 曲线压住阴影蓝偏、保住高光
    "zscale=t=bt709:m=bt709:r=tv,format=gbrp,"
    "curves=r='0/0 0.25/0.25 0.55/0.55 0.85/0.86 1/0.98'"
    ":g='0/0 0.25/0.25 0.55/0.54 0.85/0.85 1/0.98'"
    ":b='0/0 0.25/0.23 0.55/0.50 0.85/0.86 1/0.99',"
    # 3. 精细修正青/蓝/红，最后轻微降饱和避免塑料感
    "selectivecolor=cyans='-0.06 0.22 0.04 0.06':blues='-0.04 0.08 0.05 0.06':reds='-0.05 0.02 0.18 0.02',"
    "eq=gamma=1.06:contrast=1.02:saturation=0.88,"
    "format=yuv420p,setparams=color_primaries=bt709:color_trc=bt709:colorspace=bt709:range=tv"
)
```
以上是输入给 `FFmpeg` `-vf` 的参数，描述了整个实现了修复的渲染管线。可调整性和版本控制拉满。

## Neon能力展示

### 用“环形叙事”给第一天兜底

Neon 一开始就为我的视频选定了很完美的冷开场（Cold Open）——一上来就是兰曼越野跑第一名（应该也是最后的冠军）快步超越我们的片段，我觉得足够吸引眼球。
但燃完这几秒，紧接下来的第一天正片因为可用素材有限，节奏一下子就弱了下来。
Neon 收到我的质问以后，提出了 **“双冷开场 + 环形叙事”** 的补救方案：

- **冷开场1**：开篇丢出被兰曼越野跑选手超越的燃点；
- **冷开场2**：紧接着切到我全片另一个小燃点**冰川舌大下降**——视野突然打开、满眼翠绿山谷；
- **线性叙事**：字幕`24 HOURS EARLIER`，再倒回去讲出发的第一天，然后自然接回第二天（冰川舌那段）。

算是比较体面地掩盖掉第一天短板的方案。队友一开始还非常质疑我，说“你这么个小徒步视频还搞非线性叙事”。结果她看了眼我第一天的素材，瞬间就同意了。

### 抢救白平衡毁片

这次去冰岛拍摄我算是有备而去。
出发前特地查了怎么调Action Pro的白平衡来保留冰岛色彩。
不知道是我当时设错了，还是当时问的Gemini 3实在太笨给了我错的方案——结果正式开走前一天（第0天）在蓝峰(Bláhnúkur)拍的素材全是诡异的蓝色调。

当时删了好几个片段，现在有点后悔——蓝峰本来就没剩多少素材。
我尝试着让Neon查阅剩下的一个“被毁掉”的片段，看看有没有挽回的机会。
它很轻松的用FFmpeg帮我拉回来了不少。
虽然当代AI对于这样的任务的确信手拈来，但亲眼看着一个卡点被瞬间解决，还给出背后机制的解释，那一刻还是挺让人惊喜的。

{{ <frame src="wb-rescue-before-after.jpg" alt="左侧为调色专家诊断日志，右侧为参考照片、偏蓝原片与线性白平衡抢救结果的四宫格对比" caption="蓝峰白平衡抢救：从阿凡达蓝拉回自然色温的四宫格对比" width={1800} height={712} wide={true} tone="dark" /> }}

***色彩纠正的流程：***
```mermaid
---
title: "注：本图由 AI 总结生成，请谨慎阅读"
---
flowchart TD
    IN["输入：VID_002.mp4 (HEVC 压缩流)"]:::io --> DEC["1. 解码：YUV420p 8-bit · 带 BT.709 非线性 Gamma"]
    DEC --> GEOM["2. 几何对齐：scale=1920:1080, fps=30"]
    GEOM --> LIN["3. 转线性浮点 RGB：zscale=t=linear, format=gbrpf32le"]
    LIN -.- N1["原理：解掉 Gamma 并用 32位浮点，乘法超 1.0 不会高光削顶"]:::note
    LIN --> WB["4. 线性白平衡：colorchannelmixer (R×1.90, G×0.96, B×0.52)"]
    WB -.- N2["原理：等价于单反 RAW 里物理拉色温，避免发紫断层"]:::note
    WB --> GAMMA["5. 压回 Gamma RGB：zscale=t=bt709, format=gbrp"]
    GAMMA --> CURVE["6. 逐通道曲线：curves (R/G/B 样条插值 LUT 查表)"]
    CURVE -.- N3["原理：分别压暗部蓝偏、保高光；dji_d750_match 用它做 S 曲线"]:::note
    CURVE --> SEL["7. 分色微调：selectivecolor (只改青/蓝/红的 CMYK 分量)"]
    SEL -.- N4["原理：类似 PS 可选颜色，收掉残余青蓝而不影响正常色区"]:::note
    SEL --> EQ["8. 整体微调：eq (gamma=1.06, contrast=1.02, saturation=0.88)"]
    EQ --> YUV["9. 显式转回 YUV：scale=bt709:tv, format=yuv420p"]
    YUV -.- N5["原理：锁死 BT.709 矩阵防偏绿；8-bit 4:2:0 保证手机与网页可播"]:::note
    YUV --> TAG["10. 写元数据并编码：setparams=bt709:tv -> libx264 输出"]:::io
    TAG -.- N6["原理：不改像素，钉死容器色域标志，确保后续 concat 无损拼接不闪灰"]:::note

    classDef io fill:#2f9e6e20,stroke:#2f9e6e,stroke-width:1.6px
    classDef note fill:#64748b10,stroke:#64748b66,stroke-width:1px,stroke-dasharray:4 3
```

### 展示调色能力

运动相机录视频图的是方便，但画质跟我的全幅 D750 比还是差远了，尤其是把两者的素材放进同一个片段里时，落差更明显。
最典型的是兰曼最经典的彩色流纹岩，在运动相机里几乎看不到彩色了。
于是顺手让 Neon 做了一下不同设备之间色彩风格的对齐：

{{ <frame src="color-grade-action-pro.jpg" alt="Action Pro 运动相机原片与调色后画面的左右对比，展示彩色流纹岩山脊与火山口湖" caption="Action Pro 原片 vs `Match D750` 调色对比(流纹岩山脊 & 火山口湖)" width={1762} height={1086} wide={true} /> }}

Neon 的第一版，火山口湖的蓝绿就回来了一些，虽说饱和度稍微高了点，但我已经满意了。
比起色彩校准的结果本身，这种四宫格的呈现（在 Antigravity 里直接点开就能预览）带来的美感反而更让我惊喜。顺带着，它还帮我把几张逆光欠曝的单反照片也拉了回来：

{{ <frame src="ch5-dslr-exposure-lift.jpg" alt="救援直升机与越野跑终点两张欠曝单反照片的提亮前后对比" caption="欠曝 / 逆光单反照片提亮前后对比" width={1528} height={1068} wide={true} /> }}

### 展示"容错"

有一轮渲染完我看样片，发现 Neon 给照片做的缓慢推近（Ken Burns）画面明显卡顿，我还真诚地问它：“这个照片慢推的抖动，是你故意设计的吗？”
它马上意识到是 FFmpeg `zoompan` [aliasing bug](https://trac.ffmpeg.org/ticket/4298)，随即用 Pillow 64 重新实现并绕过了。

说白了，这其实是个 100% 的 AI 糊弄（AI sloppiness）案例——第一轮渲染完，没有把明显的 bug 抓出来。

### 展示"创意"

之前手动剪片的时候，我又拿GPX 在 [Google Earth Studio](https://www.google.com/earth/studio/) 做了一小段3D的虚拟航拍。

{{ <video_card url="https://www.bilibili.com/video/BV1TcpG66E6Y/" title="Jökultungur Descending（手动 Google Earth Studio 3D Flyover）" thumb="video-cover-google-earth.jpg" desc="前期用实录 GPX 轨迹在 Google Earth Studio 手动制作的 Day 2 冰川舌大下降 3D 航拍预览，最后为了沉浸感忍痛放弃。" duration="1:35" platform="Bilibili" cta="前往 B 站观看" /> }}

私以为还不错，但跟Neon 真诚讨论后觉得Google Earth Studio在正片太破坏徒步的沉浸感，又不如越野跑的冷开场来的好，于是放弃了。
出乎我意料的是，Neon在制作每一章节的标题卡的时候，又把这段GPX的数据掏了出来。做了一个兼具创意(大概率预训练里偷来的)和美感的路段标题卡。

{{ <frame src="gpx-elevation-title-cards.png" alt="四张黑底极简章节标题卡，每张标题下方绘有白色五日海拔剖面线并高亮当天路段" caption="Neon制作的基于GPS高度信息的章节标题" width={1082} height={422} wide={true} tone="dark" /> }}

## 写在最后

我私心一直希望我的视频能像 [Links](https://www.youtube.com/@linksphotograph)、[Thomas Heaton](https://www.youtube.com/@ThomasHeatonPhoto) 那样，穿插一些单反照片的展示（可能是因为我对自己拍的照片自我感觉太良好了）。
Neon 尝试着合成了一个版本的 D750 快门声，但效果很差，最后建议我自己拿出相机录一段。于是正片里的快门声，全都是我拿真机实录的：

<button type="button" class="audio-pill" data-audio-src="nikon-d750-shutter.m4a" aria-label="播放 Nikon D750 实录快门声"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>听一下 D750 快门声</span></button>

另一处藏在视频最末尾。可惜到目前为止，完整视频的 B 站后台完播率只有可怜的 **2.3%**——意味着全片我最满意、也觉得最有人味的片段，大概只有两三个人看到了。
那是在徒步的最后一天，即将离开索尔斯莫克前，我发挥旅行 E 人的本色，去请教了 Langidalur 的 Warden（山屋管理员）个小屋/营地的冰岛语发音。

***Warden 穿着粗针大毛衣，刻板印象北欧人打扮，而且面容和体型雷神索尔神似，给我留下了深刻印象。既然片尾没人看到，干脆放这里听听他的声音：***

| 中文 | 冰岛语 / 音标 (IPA) | 词根拆解 | 发音 |
| --- | --- | --- | --- |
| 兰曼劳格 | `Land-manna-laugar`<br>`/ˈlantˌmanːaˌlœiːɣar/` | `land`（内陆）+ `manna`（人们的）+ `laugar`（温泉池） | <button type="button" class="audio-pill" data-audio-src="pron-landmannalaugar.m4a" aria-label="播放 Landmannalaugar 发音"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>播放</span></button> |
| 黑曜石礁 | `Hrafn-tinnu-sker`<br>`/ˈr̥apn̥ˌtʰɪnːʏˌscɛːr/` | `hrafn`（渡鸦）+ `tinna`（燧石，合称黑曜石）+ `sker`（礁石） | <button type="button" class="audio-pill" data-audio-src="pron-hrafntinnusker.m4a" aria-label="播放 Hrafntinnusker 发音"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>播放</span></button> |
| 天鹅湖 | `Álfta-vatn`<br>`/ˈaultaˌvahtn̥/` | `álfta`（天鹅的）+ `vatn`（湖） | <button type="button" class="audio-pill" data-audio-src="pron-alftavatn.m4a" aria-label="播放 Álftavatn 发音"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>播放</span></button> |
| 赫万吉尔 | `Hvann-gil`<br>`/ˈkʰvanːˌcɪːl/` | `hvönn`（欧白芷/冰岛当归）+ `gil`（峡谷） | <button type="button" class="audio-pill" data-audio-src="pron-hvanngil.m4a" aria-label="播放 Hvanngil 发音"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>播放</span></button> |
| 埃姆斯特 | `Em-strur`<br>`/ˈɛmstrʏr/` | 古地名（原意已不可考，当地营地亦称 `Botnar`；双卷舌 `r` 是难点） | <button type="button" class="audio-pill" data-audio-src="pron-emstrur.m4a" aria-label="播放 Emstrur 发音"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>播放</span></button> |
| 长谷（兰吉达卢尔） | `Langi-dalur`<br>`/ˈlauɲcɪˌtaːlʏr/` | `langi`（长的）+ `dalur`（山谷） | <button type="button" class="audio-pill" data-audio-src="pron-langidalur.m4a" aria-label="播放 Langidalur 发音"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>播放</span></button> |
| 索尔斯莫克（索尔谷） | `Þórs-mörk`<br>`/ˈθoursˌmœr̥k/` | `Þór`（雷神索尔）+ `mörk`（林地/谷地） | <button type="button" class="audio-pill" data-audio-src="pron-thorsmork.m4a" aria-label="播放 Þórsmörk 发音"><span class="audio-pill-icon" aria-hidden="true">▶</span><span>播放</span></button> |


## 回到标题：AI能剪我的视频了吗？

这篇博客的标题来自于影视飓风和 Links 去新西兰徒步的视频[《和Links徒步三天，拍出了影视飓风最长的一期》](https://www.youtube.com/watch?v=jWNM-9Nv7LE&t=514s)（`08:34`）中Tim和Links关于维塔工作室和 AI的讨论 。

Links 问 Tim 现在人类的手搓特效是不是已经被 AI 超过了。Tim 回答还没有，顺手拿 Links 的视频举了个例子，Links 也跟着补充了自己的看法：

> **Tim**：「我有个理论叫做信息过载理论，就是 AI 没办法承载这么多上下文。比如你的视频，AI 没有办法剪，因为你的东西太多了，语料过多，结合了你过去的经历、你的感受，你又拍了大量大量的内容，AI 是没办法理解这么多的语料信息的。」
>
> **Links**：「确实，当我们去做一个什么作品的时候，我们可能是跟——比如说，这个部分跟某个电影有共鸣，这个地方跟某个小说又有一些，然后这个又跟我小时候的某个经历有关，所以才能呈现出这样的东西，对吧？我看到这个（彩虹）我就会想到《天气之子》的曲子。」

在我看来，Links 的回答是一个很好的例子。哪怕以后 AI 真有办法（而且一定会有）读懂你的全部过去，用 AI 创作也势必会改变你讲故事的方式。就像学外语时听、说、读、写调动的是不同的大脑区域一样，亲手按秒剪辑和用 AI 按分钟调度素材，其实是两种完全不同的创作状态——当 AI 接管了大量细节之后，你跳脱出了逐秒泡在画面里的过程，也就很难再凭直觉把一道彩虹和《天气之子》联系在一起。你当然也可以让 AI 继续陪你抠每一秒的细节，但这和 AI 带来的生产力提升本身是相背的。

所以 AI 对 Links 这样的成熟创作者影响或许没那么大，但对我这样的入门新手来说，尝试的门槛变低是实实在在的——再也不用去啃那些五花八门、满是“教你做事”的设计(opinionated design)的视频剪辑软件了。它还剪不了 Links 的视频，但确实已经能剪我的了。