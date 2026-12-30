---
title: The Hospital Owes Me Half My Money Back for This DNA Test
date: 2026-11-29
draft: true
taxonomies:
  tags: [ biology, algorithms ]
extra:
  review_en_pending: [ title, intro, sec-disclaimer, sec-flow ]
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

<!-- review-en:start id=sec-flow -->
Genetic testing splits roughly into two parts. The first part is the expensive one: it usually happens in a hospital lab and sequencer, using physical methods to turn the information inside your cells into raw digital data. The second part can run on most ordinary computers. It focuses on processing that raw sequencer output, assembling it into a complete genetic sequence, and checking it against external gene databases to try to make sense of clinical symptoms.
If you pay for a genetic test and only walk away with a paper report from the hospital, the most you get is a snapshot of how your genes are interpreted today.
As science moves forward and more meaningful genetic variants are discovered and added to public databases, without your raw data you could miss out on the breakthroughs from those new findings.

{{ <diagram src="content/2026-11-29-how-decoding-dna-works/dna-workflow-en.svg" caption="General genetic testing workflow" wide={true} /> }}

Let's look at the first half. If you think back to high school biology, our genetic information lives in DNA, and most cells in your body carry a complete copy of it.
The hospital asks you for a biological sample, usually blood or saliva.
In the lab, that sample is processed to strip away the rest of the cell and leave behind relatively pure DNA.

The DNA inside a single human cell is [only about 2 nanometers wide, yet stretched end to end it reaches roughly 2 meters long](https://www.ncbi.nlm.nih.gov/books/NBK26834/). It's tiny, fragile, and tightly folded.
Reading just one or a few strands of DNA on their own is both technically difficult and expensive.
Because the somatic cells in your body generally share the same DNA, standard genetic tests extract DNA from millions of cells at once.
The logic behind this is a lot like printing a million copies of the same book, tearing them into shreds, and tossing everything into a giant bag. The machine grabs random handfuls to read; grab enough of them, and you can piece the whole book back together from the overlapping parts, while even catching typos along the way.

When I got my raw DNA data back from the hospital, what I received was also nearly a hundred million of these shattered DNA fragments.
<!-- review-en:end id=sec-flow -->
