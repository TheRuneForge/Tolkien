# Documentation

The project documentation is built with [Zensical](https://zensical.org/), installed in a virtual environment.

```sh
python3 -m venv .venv-docs
.venv-docs/bin/pip install --no-deps -r requirements-docs.txt
.venv-docs/bin/zensical serve
```

The documentation site can be built locally with `.venv-docs/bin/zensical build --strict --clean`. Changes to documentation are built in CI and deployed to GitHub Pages from `main`.
