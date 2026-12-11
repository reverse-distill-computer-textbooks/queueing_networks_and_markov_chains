# Queueing Networks and Markov Chains

Original study notes for Gunter Bolch, Stefan Greiner, Hermann de Meer, and Kishor S. Trivedi’s *Queueing Networks and Markov Chains: Modeling and Performance Evaluation with Computer Science Applications*. This guide follows the 13 chapters and 265 numbered sections and subsections of the [Wiley first edition, 1998](https://onlinelibrary.wiley.com/doi/book/10.1002/0471200581), print ISBN 978-0-471-19366-1, not the revised 2006 edition.

- [Start here](start.md) for the model-selection map and labs.
- [Chapter index](CHAPTERS.md) for the independent Markdown notes.
- Intended Pages URL: [textbook reader](https://reverse-distill-computer-textbooks.github.io/queueing_networks_and_markov_chains/). This private commit does not enable a deployment. The local reader uses version-pinned CDN libraries for rendering, sanitization, and source highlighting.

## Run locally

```sh
python3 -m http.server 8000
# Open http://localhost:8000/ in your browser.
```

Run the standard-library examples and tests from the repository root:

```sh
python3 -m unittest discover -s tests -v
for lab in transient convolution; do
  python3 "examples/$lab.py"
  rustc --edition=2021 "examples/$lab.rs" -o "/tmp/$lab"
  "/tmp/$lab"
  rustc --edition=2021 --test "examples/$lab.rs" -o "/tmp/test-$lab"
  "/tmp/test-$lab"
done
```

The included license applies to the original companion only. The textbook, its figures, and its exercises are not redistributed.
