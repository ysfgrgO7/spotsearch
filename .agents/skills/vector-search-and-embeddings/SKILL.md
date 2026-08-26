---
name: vector-search-and-embeddings
description: Optimization guidelines for local embeddings (@xenova/transformers, ONNX), vector indexing, semantic search, and RAG in desktop tools.
---

# Vector Search and Local Embeddings Guide

Use this skill when implementing, tuning, or troubleshooting local semantic search and embedding pipelines.

## Key Principles & Concepts
1. **On-Device Embedding Generation**:
   - Model selection: Use quantized, lightweight models (e.g. `all-MiniLM-L6-v2`, `bge-small-en-v1.5`, or `xenova/bge-small-en-v1.5`) for fast inference on CPU.
   - Batching: Run embeddings asynchronously in workers or background threads to avoid locking the UI main thread.
2. **Vector Indexing & Distance Metrics**:
   - Similarity metrics: Cosine similarity or Normalized Dot Product for 384d / 512d vectors.
   - Storage & Querying: Store vector indices in memory, SQLite (with `sqlite-vec` or custom BLOBs), or local binary files for fast startup.
3. **Chunking Strategies**:
   - Code & Markdown: Chunk by logical blocks (functions, headings, paragraphs) rather than raw token cuts.
   - File Metadata: Prepend file paths, titles, and extensions to text chunks prior to embedding to improve contextual retrieval.
4. **Performance & Memory Hygiene**:
   - Cache model weights locally in cache directories.
   - Dispose or reuse pipeline instances to prevent WebAssembly / memory leaks.
