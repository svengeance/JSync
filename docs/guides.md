# Sentence guides

A `.jsync` guide pairs sentence translations with the frames in a lesson. Version 1 supports the official Suzume lyric video. The playlist shows which materials are available, including any guide opened in the current browser.

In **Samples**, choose **Upload guide**. To keep it for later visits, select **Guide settings and paste** → **Remember this guide in this browser**. **Remove guide** removes the browser copy and leaves the original file in place. JSync reads the file locally. The video comes from YouTube.

## File format

Save UTF-8 text up to 256 KiB, using tabs between columns. This short example uses original practice text and illustrates the first two rows of a guide.

```text
JSync/1	Xs0Lxif1u9E
0	The sea is blue.	海は|うみは|umi wa|the sea	青い|あおい|aoi|blue
168,336	I walk.	歩く|あるく|aruku|walk
```

The header contains the format version and video ID. Each subsequent row contains one or more comma-separated frame numbers, the English translation, and up to 16 words or phrases. Each phrase has four fields separated by a vertical bar, in the order Japanese, kana, rōmaji and English meaning. The Japanese fields join to form the full line. Keep the line within 90 characters and each field within 384 bytes.

Include every nonblank frame from [the timing table](../samples/suzume.tsv) exactly once, in order. Skip frame-only rows that mark instrumental gaps. A sentence can span consecutive screens within a section. The reader checks coverage before replacing the current guide. Ordinary LRC, SRT and WebVTT files use **Sources** → **Import timed text** instead.

## Local use

Open a guide in the desktop reader with `cargo run --locked -- lesson.jsync`. For a private browser preview, [build the web app](../CONTRIBUTING.md) and run `node tools/serve.mjs 8765 lesson.jsync`. The loopback server includes the guide in the local page only. Do not share that page's source. The static build never includes the file.
