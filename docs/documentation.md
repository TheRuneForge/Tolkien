# Dokumentation

Projektets dokumentation byggs med [Zensical](https://zensical.org/), installerat i en virtuell miljö.

```sh
python3 -m venv .venv-docs
.venv-docs/bin/pip install --require-hashes -r requirements-docs.txt
.venv-docs/bin/zensical serve
```

Sajten kan byggas lokalt med `.venv-docs/bin/zensical build --strict --clean`. Ändringar i dokumentationen byggs i CI och publiceras på GitHub Pages från `main`.
