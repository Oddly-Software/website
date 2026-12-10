+++
title = "Research papers"
kind = "Reading"
tagline = "The papers behind our plans, each linked to its source."
status = "69 papers"
order = 6
+++
In early December 2026 we read 69 research papers, plus the paper behind the Strata engine, looking for ideas that could make local models faster on a 12 GB Intel card. Every paper below links to its home on arXiv, where you can read the abstract or download the PDF. We link rather than copy, because each paper belongs to its authors. Their speed figures were mostly measured on NVIDIA hardware, not ours.
After each title is our verdict, taken from reading the whole paper. These verdicts feed the ideas on the [roadmap](/llama/next).

## Draft-and-check

- [Speculative Decoding: Performance or Illusion?](https://arxiv.org/abs/2601.11580) *A rule we follow: measure draft cost and per-position acceptance; keep chains short* [arXiv 2601.11580](https://arxiv.org/abs/2601.11580) [PDF](https://arxiv.org/pdf/2601.11580)
- [Goose: Anisotropic Speculation Trees for Training-Free Speculative Decoding](https://arxiv.org/abs/2604.02047) *Maybe later: context-copy chain only, days; no 60-node tree* [arXiv 2604.02047](https://arxiv.org/abs/2604.02047) [PDF](https://arxiv.org/pdf/2604.02047)
- [Cacheback: Speculative Decoding With Nothing But Cache](https://arxiv.org/abs/2511.21699) *Not for us: already covered by ngram-cache* [arXiv 2511.21699](https://arxiv.org/abs/2511.21699) [PDF](https://arxiv.org/pdf/2511.21699)
- [EntMTP: Entropy Guided Multi Token Prediction](https://arxiv.org/abs/2606.27550) *Not for us: idea exists as p_min* [arXiv 2606.27550](https://arxiv.org/abs/2606.27550) [PDF](https://arxiv.org/pdf/2606.27550)
- [Multi-Token Prediction Done Right](https://arxiv.org/abs/2610.38331) *Not for us: training-side* [arXiv 2610.38331](https://arxiv.org/abs/2610.38331) [PDF](https://arxiv.org/pdf/2610.38331)
- [Multi-Token Prediction via Self-Distillation](https://arxiv.org/abs/2602.06019) *Not for us: lossy, needs training* [arXiv 2602.06019](https://arxiv.org/abs/2602.06019) [PDF](https://arxiv.org/pdf/2602.06019)
- [A Practical Investigation of Training-free Relaxed Speculative Decoding](https://arxiv.org/abs/2607.08690) *A rule we follow: tune lossless draft length before any relaxation; relaxation breaks the accuracy rule* [arXiv 2607.08690](https://arxiv.org/abs/2607.08690) [PDF](https://arxiv.org/pdf/2607.08690)
- [Quantize the Target, Quantize the Drafter (Qwen3.5-4B)](https://arxiv.org/abs/2607.04244) *Worth doing: 4-bit Mellum helper test* [arXiv 2607.04244](https://arxiv.org/abs/2607.04244) [PDF](https://arxiv.org/pdf/2607.04244)
- [LumoTree: Path-Parallel Speculative Verification for Hybrid Models](https://arxiv.org/abs/2609.23900) *Maybe later: use built-in MTP; tree itself No* [arXiv 2609.23900](https://arxiv.org/abs/2609.23900) [PDF](https://arxiv.org/pdf/2609.23900)
- [ReaDy: Recurrent States as Context for Speculative Drafting](https://arxiv.org/abs/2610.20503) *Maybe later: Qwen 3.8 DSpark drafter; reader itself No* [arXiv 2610.20503](https://arxiv.org/abs/2610.20503) [PDF](https://arxiv.org/pdf/2610.20503)
- [SpecLA: Speculative Decoding for Linear-Attention Models](https://arxiv.org/abs/2607.16673) *Not for us: our copy already rolls back state* [arXiv 2607.16673](https://arxiv.org/abs/2607.16673) [PDF](https://arxiv.org/pdf/2607.16673)

## Expert models

- [S2-MoE: Self-Speculative Decoding for MoE on Edge Devices (llama.cpp)](https://arxiv.org/abs/2608.15018) *Maybe later: after expert offload exists; its reuse gating is lossy* [arXiv 2608.15018](https://arxiv.org/abs/2608.15018) [PDF](https://arxiv.org/pdf/2608.15018)
- [RIVET: Router-Informed Expert Tailoring for MoE Self-Speculative Decoding](https://arxiv.org/abs/2612.01990) *Maybe later, low priority: fixed fewer-experts self-draft for models without MTP* [arXiv 2612.01990](https://arxiv.org/abs/2612.01990) [PDF](https://arxiv.org/pdf/2612.01990)
- [MoE-Spec: Expert Budgeting for Efficient Speculative Decoding](https://arxiv.org/abs/2602.16052) *Not for us: lossy verify; rule: verify cost grows with experts touched* [arXiv 2602.16052](https://arxiv.org/abs/2602.16052) [PDF](https://arxiv.org/pdf/2602.16052)
- [EVICT: Adaptive Verification for MoE Speculative Decoding](https://arxiv.org/abs/2605.00342) *Maybe later: chain form: choose draft length from a measured cost table; hours to a day* [arXiv 2605.00342](https://arxiv.org/abs/2605.00342) [PDF](https://arxiv.org/pdf/2605.00342)
- [Accelerate Speculative Decoding with Sparse Computation in Verification](https://arxiv.org/abs/2512.21911) *Not for us: approximate verify, no speed numbers* [arXiv 2512.21911](https://arxiv.org/abs/2512.21911) [PDF](https://arxiv.org/pdf/2512.21911)
- [Does Mixture-of-Experts Help on Consumer and Edge Hardware?](https://arxiv.org/abs/2606.21428) *Background reading* [arXiv 2606.21428](https://arxiv.org/abs/2606.21428) [PDF](https://arxiv.org/pdf/2606.21428)

## Compression

- [SpQt: Practical activation sparsity for quantized LLMs on personal devices (llama.cpp)](https://arxiv.org/abs/2511.04477) *Parked: only a cheap offline KL test on dense Qwen 3.8 27B* [arXiv 2511.04477](https://arxiv.org/abs/2511.04477) [PDF](https://arxiv.org/pdf/2511.04477)
- [NariQ: Sub-3-Bit Quantization for Long-Horizon Agentic Tasks (llama.cpp fork)](https://arxiv.org/abs/2611.26157) *Background reading: not Ready: new trellis format and NVIDIA kernels; its KL is the target for our 2-3 bit files* [arXiv 2611.26157](https://arxiv.org/abs/2611.26157) [PDF](https://arxiv.org/pdf/2611.26157)
- [Which Quantization Should I Use? llama.cpp quantization evaluation](https://arxiv.org/abs/2601.14277) *A rule we follow: weak* [arXiv 2601.14277](https://arxiv.org/abs/2601.14277) [PDF](https://arxiv.org/pdf/2601.14277)
- [Shifter Quantization: Compact Representations for Native Integer Computation](https://arxiv.org/abs/2611.33080) *Background reading* [arXiv 2611.33080](https://arxiv.org/abs/2611.33080) [PDF](https://arxiv.org/pdf/2611.33080)
- [ITQ3_S: 3-bit Interleaved Ternary Quantization with Rotation-Domain Smoothing](https://arxiv.org/abs/2603.27914) *Not for us: doubtful paper* [arXiv 2603.27914](https://arxiv.org/abs/2603.27914) [PDF](https://arxiv.org/pdf/2603.27914)
- [ProQuant: Ultra-Low-Bit Quantization of Mixture-of-Experts Models](https://arxiv.org/abs/2610.30779) *A rule we follow: perplexity hides generation collapse at 2-3 bit MoE; avoid 1-bit experts* [arXiv 2610.30779](https://arxiv.org/abs/2610.30779) [PDF](https://arxiv.org/pdf/2610.30779)
- [SSR: Sparse Segment Reduction for Ternary GEMM Acceleration](https://arxiv.org/abs/2610.08403) *Not for us: CPU-only, ternary* [arXiv 2610.08403](https://arxiv.org/abs/2610.08403) [PDF](https://arxiv.org/pdf/2610.08403)
- [Bitnet.cpp: Efficient Edge Inference for Ternary LLMs](https://arxiv.org/abs/2502.11880) *Background reading: our Q2_0 SYCL path covers Bonsai* [arXiv 2502.11880](https://arxiv.org/abs/2502.11880) [PDF](https://arxiv.org/pdf/2502.11880)
- [H-Scale: Hessian-Guided Scale Refinement for NVFP4](https://arxiv.org/abs/2608.28113) *Worth doing: file-maker change* [arXiv 2608.28113](https://arxiv.org/abs/2608.28113) [PDF](https://arxiv.org/pdf/2608.28113)
- [MatMoE: Dynamic Mixed-Precision Experts (llama.cpp)](https://arxiv.org/abs/2611.01704) *Not for us* [arXiv 2611.01704](https://arxiv.org/abs/2611.01704) [PDF](https://arxiv.org/pdf/2611.01704)

## Long conversations

- [KVTuner: Layer-Wise Mixed-Precision KV Cache Quantization](https://arxiv.org/abs/2502.04420) *Maybe later: not Ready: one KV type per cache; no-code test of -ctk q8_0 -ctv q4_0 first* [arXiv 2502.04420](https://arxiv.org/abs/2502.04420) [PDF](https://arxiv.org/pdf/2502.04420)
- [Kascade: A Practical Sparse Attention Method for Long-Context Inference](https://arxiv.org/abs/2512.16391) *Maybe later, low priority: only if attention is a large share of decode* [arXiv 2512.16391](https://arxiv.org/abs/2512.16391) [PDF](https://arxiv.org/pdf/2512.16391)
- [Coverage-Verified Sparse Attention for Long-Context Decoding](https://arxiv.org/abs/2611.10634) *Background reading: how to guard sparse attention* [arXiv 2611.10634](https://arxiv.org/abs/2611.10634) [PDF](https://arxiv.org/pdf/2611.10634)
- [QuantSpec: Self-Speculative Decoding with Hierarchical Quantized KV Cache](https://arxiv.org/abs/2502.10424) *Not for us* [arXiv 2502.10424](https://arxiv.org/abs/2502.10424) [PDF](https://arxiv.org/pdf/2502.10424)
- [KVLinC: KV Cache Quantization with Hadamard Rotation and Linear Correction](https://arxiv.org/abs/2510.05373) *Not for us* [arXiv 2510.05373](https://arxiv.org/abs/2510.05373) [PDF](https://arxiv.org/pdf/2510.05373)
- [Benchmarking KV-Cache Optimizations for Long-Context Serving](https://arxiv.org/abs/2607.05399) *A rule we follow: test KV choices per task type, incl. summarisation* [arXiv 2607.05399](https://arxiv.org/abs/2607.05399) [PDF](https://arxiv.org/pdf/2607.05399)
- [Multi-layer Indexer: Overlapping Selection and Attention in DeepSeek Sparse Attention](https://arxiv.org/abs/2611.03768) *Background reading* [arXiv 2611.03768](https://arxiv.org/abs/2611.03768) [PDF](https://arxiv.org/pdf/2611.03768)
- [Guess-Verify-Refine: Data-Aware Top-K for Sparse-Attention Decoding](https://arxiv.org/abs/2604.22312) *Not for us* [arXiv 2604.22312](https://arxiv.org/abs/2604.22312) [PDF](https://arxiv.org/pdf/2604.22312)
- [LiteTopK: Fused Indexer-TopK Kernel for Long-Context Sparse Attention](https://arxiv.org/abs/2607.11976) *Not for us* [arXiv 2607.11976](https://arxiv.org/abs/2607.11976) [PDF](https://arxiv.org/pdf/2607.11976)
- [Faster Than Flash: Attention Sparsity for Long-Context Decoding](https://arxiv.org/abs/2609.00097) *Maybe later: after measuring attention share* [arXiv 2609.00097](https://arxiv.org/abs/2609.00097) [PDF](https://arxiv.org/pdf/2609.00097)
- [Where Activation Sparsity and KV-Cache Sparsity Cross in LLM Decoding](https://arxiv.org/abs/2609.33889) *A rule we follow: byte formula decides weights-skip vs KV-skip; weights-skip is weakest for us* [arXiv 2609.33889](https://arxiv.org/abs/2609.33889) [PDF](https://arxiv.org/pdf/2609.33889)
- [LeapQuant: Recurrent State Quantization for Linear Attention](https://arxiv.org/abs/2609.38166) *A rule we follow: keep recurrent state F32* [arXiv 2609.38166](https://arxiv.org/abs/2609.38166) [PDF](https://arxiv.org/pdf/2609.38166)
- [GAAC: Lossless KV Compression on Personal Devices](https://arxiv.org/abs/2610.38210) *Not for us* [arXiv 2610.38210](https://arxiv.org/abs/2610.38210) [PDF](https://arxiv.org/pdf/2610.38210)
- [Dual-Band Attention: Block-Sparse Prefill](https://arxiv.org/abs/2612.01823) *Not for us* [arXiv 2612.01823](https://arxiv.org/abs/2612.01823) [PDF](https://arxiv.org/pdf/2612.01823)

## Thinking less

- [PUMA: Semantic-Preserving Early Exit for Reasoning Models](https://arxiv.org/abs/2605.17672) *Maybe later, low priority: try a simple thinking budget and loop stop first* [arXiv 2605.17672](https://arxiv.org/abs/2605.17672) [PDF](https://arxiv.org/pdf/2605.17672)

## Hybrid and new model types

- [SPARE: Recurrent Memory Compression for Hybrid Language Models](https://arxiv.org/abs/2611.07552) *Not for us* [arXiv 2611.07552](https://arxiv.org/abs/2611.07552) [PDF](https://arxiv.org/pdf/2611.07552)
- [PlaidQ: Distilled Continuous Diffusion Language Models Write Code in Few Steps](https://arxiv.org/abs/2609.04531) *Not for us* [arXiv 2609.04531](https://arxiv.org/abs/2609.04531) [PDF](https://arxiv.org/pdf/2609.04531)
- [Engram: Conditional Memory via Scalable Lookup](https://arxiv.org/abs/2601.07372) *Background reading: already implemented in qwen4exp, lazily read from main memory* [arXiv 2601.07372](https://arxiv.org/abs/2601.07372) [PDF](https://arxiv.org/pdf/2601.07372)
- [GateRQ: Per-Lookup Precision for Quantized Conditional Memory](https://arxiv.org/abs/2610.35985) *Not for us* [arXiv 2610.35985](https://arxiv.org/abs/2610.35985) [PDF](https://arxiv.org/pdf/2610.35985)
- [Tail-Replay: Prefix Caching for Hybrid LLMs](https://arxiv.org/abs/2608.30310) *Background reading: approximate; exact checkpoints exist* [arXiv 2608.30310](https://arxiv.org/abs/2608.30310) [PDF](https://arxiv.org/pdf/2608.30310)
- [SinkState: On-the-Fly SVD of Recurrent States for Hybrid LLM Serving](https://arxiv.org/abs/2611.14246) *Not for us* [arXiv 2611.14246](https://arxiv.org/abs/2611.14246) [PDF](https://arxiv.org/pdf/2611.14246)
- [FlashQLA: Efficient Context Parallelism for Gated DeltaNet](https://arxiv.org/abs/2611.32039) *Maybe later: profile Gated DeltaNet share of prompt time first; not for LFM2.5* [arXiv 2611.32039](https://arxiv.org/abs/2611.32039) [PDF](https://arxiv.org/pdf/2611.32039)

## Big models on small cards

- [Efficient CPU-GPU Collaborative Inference for MoE LLMs on Memory-Limited Systems](https://arxiv.org/abs/2512.16473) *Maybe later: design sketch for idea 3* [arXiv 2512.16473](https://arxiv.org/abs/2512.16473) [PDF](https://arxiv.org/pdf/2512.16473)
- [FlashMoE: ML-Based Cache Replacement for MoE Inference from SSD](https://arxiv.org/abs/2601.17063) *Background reading: recency + frequency beats LRU; no trained net* [arXiv 2601.17063](https://arxiv.org/abs/2601.17063) [PDF](https://arxiv.org/pdf/2601.17063)
- [Edge0: Serving 35B MoEs from SSD with Trained Routing Prediction](https://arxiv.org/abs/2609.18063) *Not for us* [arXiv 2609.18063](https://arxiv.org/abs/2609.18063) [PDF](https://arxiv.org/pdf/2609.18063)
- [CCAMoE: Cache-Conditioned Adaptive Inference for Offloaded MoE](https://arxiv.org/abs/2611.28550) *Maybe later: after an expert cache exists* [arXiv 2611.28550](https://arxiv.org/abs/2611.28550) [PDF](https://arxiv.org/pdf/2611.28550)
- [A 35B Hybrid MoE (Qwen3.6-35B-A3B) on a 6GB 2011 GPU](https://arxiv.org/abs/2606.24031) *Rule/reference: prefix snapshots already exist as llama-server context checkpoints* [arXiv 2606.24031](https://arxiv.org/abs/2606.24031) [PDF](https://arxiv.org/pdf/2606.24031)
- [MoE-CORE: Coordinated Expert Offloading and Residency](https://arxiv.org/abs/2610.01950) *Maybe later: reference design for idea 3: history-aware eviction, one-expert prefetch* [arXiv 2610.01950](https://arxiv.org/abs/2610.01950) [PDF](https://arxiv.org/pdf/2610.01950)
- [ExactMoE: Memory-Efficient W4A16 Expert Caching](https://arxiv.org/abs/2608.15383) *Not for us* [arXiv 2608.15383](https://arxiv.org/abs/2608.15383) [PDF](https://arxiv.org/pdf/2608.15383)

## Intel card tuning

- [From Roofline to Ruggedness: GEMM performance landscape (measured on Arc B580)](https://arxiv.org/abs/2605.29752) *Maybe later, low priority: its +30% is against a library we do not use; one-day oneDNN check* [arXiv 2605.29752](https://arxiv.org/abs/2605.29752) [PDF](https://arxiv.org/pdf/2605.29752)
- [Xe-Forge: LLM-Powered Kernel Optimization for Intel GPU](https://arxiv.org/abs/2605.26118) *A rule we follow: harness separation* [arXiv 2605.26118](https://arxiv.org/abs/2605.26118) [PDF](https://arxiv.org/pdf/2605.26118)
- [Emulating DGEMM with INT8 Matrix Engines on Intel Arc (Xe2)](https://arxiv.org/abs/2610.26945) *Background reading: oneMKL INT8 traps on Battlemage* [arXiv 2610.26945](https://arxiv.org/abs/2610.26945) [PDF](https://arxiv.org/pdf/2610.26945)
- [Cascadia: Resident 975B MoE (Inkling) on Eleven AI PCs with Arc iGPUs](https://arxiv.org/abs/2610.07219) *Background reading* [arXiv 2610.07219](https://arxiv.org/abs/2610.07219) [PDF](https://arxiv.org/pdf/2610.07219)

## Expert maths

- [Integer-Exact Microscaling: 4-Bit Weight Formats for INT8 Matrix Units](https://arxiv.org/abs/2611.00486) *Background reading: helps prefill only; decode already uses int8 dot products* [arXiv 2611.00486](https://arxiv.org/abs/2611.00486) [PDF](https://arxiv.org/pdf/2611.00486)
- [MonoMoE: Fused Mega-kernel for Quantized MoE Decoding](https://arxiv.org/abs/2609.04244) *Maybe later: measure kernel count and idle gaps per MoE layer only; no port* [arXiv 2609.04244](https://arxiv.org/abs/2609.04244) [PDF](https://arxiv.org/pdf/2609.04244)
- [Decoding the Skew: Distribution-Aware MoE Kernel Dispatch](https://arxiv.org/abs/2607.23099) *Not for us* [arXiv 2607.23099](https://arxiv.org/abs/2607.23099) [PDF](https://arxiv.org/pdf/2607.23099)
- [Cross-Platform Fused MoE Dispatch in Triton](https://arxiv.org/abs/2605.23911) *Maybe later, low priority: fused gate/up already on decode* [arXiv 2605.23911](https://arxiv.org/abs/2605.23911) [PDF](https://arxiv.org/pdf/2605.23911)

## AI-written card code

- [Harness Engineering for LLM-Driven GPU Kernel Generation](https://arxiv.org/abs/2607.17979) *A rule we follow: full-shape gates; replay top-k style kernels with many seeds* [arXiv 2607.17979](https://arxiv.org/abs/2607.17979) [PDF](https://arxiv.org/pdf/2607.17979)
- [Enforcing Batch Invariance in Agentic Kernel Generation](https://arxiv.org/abs/2610.36623) *A rule we follow: does a verify window or busy slot change logits* [arXiv 2610.36623](https://arxiv.org/abs/2610.36623) [PDF](https://arxiv.org/pdf/2610.36623)
- [Don't Regenerate, Debug: Repairing Near-Miss Accelerator Kernels](https://arxiv.org/abs/2608.02712) *A rule we follow: full coverage, anti-fallback check, rollback* [arXiv 2608.02712](https://arxiv.org/abs/2608.02712) [PDF](https://arxiv.org/pdf/2608.02712)

## Strata comparison

- [Strata-Paper.pdf: the Strata engine's own paper](https://arxiv.org/abs/(Strata)) *Background reading* [arXiv (Strata)](https://arxiv.org/abs/(Strata)) [PDF](https://arxiv.org/pdf/(Strata))

## Testing and measuring

- [Where Greedy Evaluation Noise Comes From (vLLM, Blackwell)](https://arxiv.org/abs/2612.01085) *Worth doing: test practice* [arXiv 2612.01085](https://arxiv.org/abs/2612.01085) [PDF](https://arxiv.org/pdf/2612.01085)
- [Evaluating LLM Inference Optimizations on Apple Silicon](https://arxiv.org/abs/2610.31479) *A rule we follow: measure before building* [arXiv 2610.31479](https://arxiv.org/abs/2610.31479) [PDF](https://arxiv.org/pdf/2610.31479)

## Strata

- [Strata: the engine's own paper](https://github.com/Niko1221/Strata) *Background reading: design of its expert cache; its numbers are from NVIDIA cards* [Source on GitHub](https://github.com/Niko1221/Strata/tree/main/docs/paper)
