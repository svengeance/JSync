# Sentence guides

Choose **Read guide** in the Samples playlist. The [built-in guide](../samples/suzume.jsync) includes the Japanese text, English translations, readings and video timing. It works as soon as the reader loads. Choose **Download .jsync** to save a copy of the current guide.

To use a custom file, open **Samples** → **Use a different guide** → **Upload guide**. The reader checks that the guide matches the video before switching. Select **Remember this guide in this browser** to keep that override across visits. **Use built-in guide** removes the browser copy and restores the bundled guide. This leaves the original file in place.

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
