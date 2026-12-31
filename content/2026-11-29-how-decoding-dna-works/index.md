---
title: The Hospital Owes Me Half My Money Back for This DNA Test
date: 2026-11-29
draft: true
taxonomies:
  tags: [ biology, algorithms ]
extra:
  review_en_pending: [ sec-aos-count ]
---

I've had some symptoms for a long time that clinical medicine hasn't been able to explain clearly.
I wanted to understand my own body better, so I decided to get a genetic test this year.
What I got back was a single page with just a few brief conclusions, no sources for any of them, and several of the questions I raised were unanswered.

If all the information a genetic test can provide is 100%, I feel like the hospital's report gave me less than 0.01%.
After I pushed hard for it, the hospital finally handed over my full raw data.
I ended up analyzing my own DNA, found a lot of meaningful answers, and solved some of the mysteries about my body. I think the hospital owes me at least half my money back!
So next, I want to share my journey going down the rabbit hole of gene sequencing and analysis.

<!-- more -->

***Disclaimer: I have no background in biology. Everything listed here is for reference only, with no guarantee of accuracy.***

### Genetic Testing Steps

Genetic testing splits roughly into two parts. The first part is the expensive one: it usually happens in a hospital lab and sequencer, using physical methods to turn the information inside your cells into raw digital data. The second part can run on most ordinary computers. It focuses on processing that raw sequencer output, assembling it into a complete genetic sequence, and checking it against external gene databases to try to make sense of clinical symptoms.
If you pay for a genetic test and only walk away with a paper report from the hospital, the most you get is a snapshot of how your genes are interpreted today.
As science moves forward and more meaningful genetic variants are discovered and added to public databases, without your raw data you could miss out on the breakthroughs from those new findings.

{{ <diagram src="content/2026-11-29-how-decoding-dna-works/dna-workflow-en.svg" caption="General genetic testing workflow" wide={true} /> }}

Let's look at the first half. If you think back to high school biology, our genetic information lives in DNA, and most cells in your body carry a complete copy of it.
The hospital asks you for a biological sample, usually blood or saliva.
In the lab, that sample is processed to strip away the rest of the cell and leave behind relatively pure DNA.

The DNA inside a single human cell is [only about 2 nanometers wide, yet stretched end to end, it reaches roughly 2 meters long](https://www.ncbi.nlm.nih.gov/books/NBK26834/). It's tiny, fragile, and tightly folded.
Reading just one or a few strands of DNA on their own is both technically difficult and expensive.
Because the somatic cells in your body generally share the same DNA, standard genetic tests extract DNA from millions of cells at once.
The logic behind this is a lot like printing a million copies of the same book, tearing them into shreds, and tossing everything into a giant bag. The machine grabs random handfuls to read; grab enough of them, and you can piece the whole book back together from the overlapping parts, while even catching typos along the way.

When I got my raw DNA data back from the hospital, what I received was also nearly a hundred million of these shattered DNA fragments.

### One Hundred Million Pieces of Me

When I first asked the hospital for my raw data, I didn't really know what to expect. Still, getting two gzip files at 6 GB each caught me off guard.

The two files are named `R1.fq.gz` and `R2.fq.gz`. That naming isn't arbitrary: it's the de facto delivery standard in DNA sequencing, called the [FASTQ format](https://en.wikipedia.org/wiki/FASTQ_format) (named after its predecessor **FASTA** plus **Q** for quality scores, with the extension often shortened to `.fq`).
The two files hold strictly paired halves of the data, read sequentially from the left and right ends of each DNA fragment and written into `R1` and `R2` respectively.
Because `.fq` is sequential streaming text, paired with streaming gzip compression, downstream pipelines can read the gzip files directly without the need to decompress them. (Though, naturally, my very first instinct was to unzip them anyway...)

If you peek at the first few lines of `R1.fq.gz` from the command line, the structure looks roughly like this (`R2` has the exact same layout):

```bash
$ zcat R1.fq.gz | head -n 12
@V350000123L1C001R00100001290/1
GCTAGCATGCTTAGGCTAGCATCGATCGATGCTAGCATGC...
+
FFFFFFFFFFFFFFFF:FFFFFFF,FFFFFFFFFFFFFFF...
@V350000123L1C001R00100001295/1
CGATCGATGCTAGCTTAGGCTAGCATGCTAGCATCGATCG...
+
FFFFFFFFFEFFFFFFF:FFFFFFFFF,FFFFFFFFFFFF...
@V350000123L1C001R00100001304/1
TAGCTAGCATCGATCGATGCTAGCATGCTTAGGCTAGCAT...
+
FFFFFFFFFFF:FFFFFFFEFFFFFFFFFFFFFFFFFFFF...
```

<!-- review-en:start id=sec-aos-count -->
A FASTQ file is essentially one long array where each element packs four pieces of information split across four lines. (If you come from a software engineering background, it's very close to an Array of Structs.) Across my two files, there are roughly 127 million of these elements.
<!-- review-en:end id=sec-aos-count -->

- The first line starts with `@`. The FASTQ spec is very loose about what goes here, as long as it serves as a unique ID to pair up the two separate `R1` and `R2` files. AI told me that different sequencer manufacturers each have their own format:

  | Common Platform | Typical Line 1 Format (Redacted) | Key Fields |
  | --- | --- | --- |
  | **[Illumina](https://en.wikipedia.org/wiki/Illumina,_Inc.)** | `@SEQ001:12:FC0001:1:1101:1420:2180 1:N:0:ATCACG` | Colon-separated `instrument:run:flowcell:lane:tile:X:Y`; after the space, `1`/`2` marks R1/R2, `N` means it passed quality check (`Y` = failed), `0` represents the control bits, and `ATCACG` is the sample ID |
  | **[MGI (BGI)](<https://en.wikipedia.org/wiki/MGI_(company)>)** | `@V350000123L1C001R00100001290/1` | Compact, no spaces: `V...` is the single-use flow cell (disposable glass chip) ID, `L1` is the lane, `C001R001` is the camera field-of-view grid (equivalent to Illumina's tile), `00001290` is the spot index inside that view (equivalent to `X`, `Y`), and `/1` or `/2` at the end marks R1/R2 |

  *(Note: many testing labs rename the first line before handing over raw data to strip out machine IDs and batch info, while still guaranteeing the IDs remain unique.)*

  Judging by the format of my files, the sequencer used for my test was most likely made by MGI.

- The second line is the DNA base sequence, consisting of `A/C/T/G`. If you recall from high school biology, the two strands of DNA pair up as `A ↔ T` and `C ↔ G`; they are complementary mirror images of each other, and each carries the full information on its own. A single strand has **a direction**: chemists label its two ends `5'` and `3'`. The natural enzyme used to read and copy DNA (DNA polymerase) [can only synthesize a new strand in one direction, from `5'` to `3'`](https://www.ncbi.nlm.nih.gov/books/NBK26850/). Sequencers rely on DNA polymerase too, so `R1` and `R2` are the reads captured from the two opposite directions of a double strand. The diagram below shows how they line up:

{{ <diagram src="content/2026-11-29-how-decoding-dna-works/fastq-paired-en.svg" caption="Double-stranded DNA complementarity and paired-end R1/R2 reads: left end of the top strand goes into R1.fq.gz, right end of the complementary strand into R2.fq.gz" wide={true} /> }}

As for why it's designed this way, we'll get into that in a later section.

- The third line is, according to AI, a legacy artifact from early versions of the format. Not much to say there.

- The fourth line encodes read confidence in a rather "weird" way (known as [Phred quality scores](https://en.wikipedia.org/wiki/Phred_quality_score)): it takes the sequencer's estimated error probability `P_err` for each base, converts it to a logarithmic scale and rounds it to an integer `Q`, then adds `33` to map it onto a single printable ASCII character (skipping the first 33 non-printable control characters and space), so every score lines up column-by-column with the bases on line 2:

{% <equation> %}
<math display="block">
  <mrow>
    <mi>Q</mi>
    <mo>=</mo>
    <mo>&#x2212;</mo><mn>10</mn><mo>&#x2062;</mo><msub><mi>log</mi><mn>10</mn></msub><mo>(</mo><msub><mi>P</mi><mtext>err</mtext></msub><mo>)</mo>
    <mo>,</mo>
    <mspace width="2em"/>
    <msub><mi>P</mi><mtext>err</mtext></msub>
    <mo>=</mo>
    <msup><mn>10</mn><mrow><mo>&#x2212;</mo><mfrac><mi>Q</mi><mn>10</mn></mfrac></mrow></msup>
    <mo>,</mo>
    <mspace width="2em"/>
    <mtext>ASCII</mtext><mo>=</mo><mi>Q</mi><mo>+</mo><mn>33</mn>
  </mrow>
</math>
{% </equation> %}

  For example, the `F`s on line 4 (ASCII 70) mean `Q = 37 (70 - 33)`. Working backward gives an error rate of `10^(-3.7) ≈ 0.02%`, or roughly **99.98%** accuracy for the matching base on line 2. Other common characters include `,` (ASCII 44, `Q = 11`, ~92% accuracy) and `:` (ASCII 58, `Q = 25`, ~99.7% accuracy) from the snippet above, plus the industry benchmark `?` (ASCII 63, `Q = 30`, **99.9%** accuracy).

  What strikes me as weird about this encoding is mostly the `+33` trick to force it into readable ASCII. Biologists really have a "romantic" streak, don't they? The log scale looks identical to decibels, bringing back dark memories of dealing with RF engineering, though here it seems to be more about convenient quantization and compression than making mental math easier.

{{ <diagram src="content/2026-11-29-how-decoding-dna-works/fastq-phred-en.svg" caption="Phred log-scale confidence and single-character ASCII+33 encoding: aligns column-by-column in a terminal while packing orders of magnitude of error rates into 1 byte" wide={true} /> }}

To me, FASTQ feels like a "Frankenstein" design. It uses a tiny bit of cleverness to compress data, but only a tiny bit. Packing four completely different kinds of data into an **Array of Structs** compresses far worse than splitting them into a **Struct of Arrays** before feeding them to streaming gzip. It clearly cared more about looking readable in a terminal than about storage efficiency. Sure enough, AI dug up some of the history behind how it ended up this way:

- **1988 ([FASTA](https://en.wikipedia.org/wiki/FASTA_format))**: Early sequencing datasets were tiny, so scientists cared more about opening files in a text editor or poking at them with Unix commands than worrying about today's tens or hundreds of gigabytes.
- **1998 (`.fasta` + `.qual` split files)**: During the Human Genome Project, [Ewing & Green introduced Phred quality scores](https://pubmed.ncbi.nlm.nih.gov/9521922/), originally stored in a separate `.qual` file of space-separated numbers next to `.fasta`. Do even a little filtering, and the two files could easily fall out of sync.
- **~2000 → 2010 (stitched into FASTQ)**: To keep sequences and quality scores locked inside one file, engineers squeezed each score into a single ASCII character right below the sequence, using a `+` line as a quick patch in between. Once high-throughput sequencing exploded, the community finally standardized on `Phred+33` in 2010, and we've been living with it ever since.

Looking back, all that historical baggage bought single-file consistency and out-of-the-box compatibility with Unix text pipes (`head`, `grep`, `awk`). (Actually, it feels weirdly well-suited for today's AI tool calls. I have no idea whether hospitals or research labs are doing autopiloted genetic analysis yet, though modern LLMs are already surprisingly good at memorizing gene sequences; they've clearly seen plenty of genomes during pretraining.)

So FASTQ really only serves as the "upstream universal interface" straight off the sequencer. Once we actually start aligning these fragments back to the genome, we'll quickly leave this Frankenstein format behind for indexed binary **[BAM](<https://en.wikipedia.org/wiki/BAM_(file_format)>)**, and eventually **[CRAM](<https://en.wikipedia.org/wiki/CRAM_(file_format)>)**, a nerdy format that actually follows a **Struct of Arrays** columnar layout and only stores diffs against a reference genome.

{{ <diagram src="content/2026-11-29-how-decoding-dna-works/dna-formats-timeline-en.svg" caption="Evolution of DNA sequencing data formats: FASTQ serves as the plain-text upstream handoff before downstream alignment moves to binary BAM and columnar CRAM" wide={true} /> }}

---

Since we have all this confidence data, I couldn't resist checking whether the hospital's sequencing run was actually solid.
Running [`fastp`](https://github.com/opengene/fastp) quickly gives you confidence trends across multiple dimensions of the whole dataset.

Here are the mean confidence curves by base position for my `R1` and `R2` files.
Remember how sequencers use DNA polymerase to read bases one by one? As DNA polymerase marches further down a strand, a gradual drop in accuracy toward the later positions is a completely normal consequence of the underlying physics.

{{ <frame src="fastp-read1-quality.jpg" alt="Mean per-base confidence curve for Read 1 generated by fastp, spanning positions 1 to 150 with the y-axis steady between 37.1 and 37.3" caption="mean per-base confidence for Read 1 (notice the y-axis is zoomed into 37.05–37.50, or ~99.98% accuracy throughout)" width={710} height={490} tone="light" /> }}

{{ <frame src="fastp-read2-quality.jpg" alt="Mean per-base confidence curve for Read 2 generated by fastp, spanning positions 1 to 150 with a gentle slope from 37.5 down to 37.0" caption="mean per-base confidence for Read 2 (showing a slight signal decay toward the end, yet still holding around Q ≈ 37 at position 150)" width={710} height={510} tone="light" /> }}
