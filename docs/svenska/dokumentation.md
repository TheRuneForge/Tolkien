# Dokumentation

Projektets dokumentation byggs med [Zensical](https://zensical.org/), installerat från PyPI i repots lokala `.venv-docs/`. Python och venv kommer från Ubuntus APT-arkiv; Zensical och dess helt pinnade Python-beroenden är det dokumenterade undantaget.

Instruktionerna förutsätter Ubuntu 26.04 LTS, som tillhandahåller Python 3.14 via APT.

```sh
sudo apt-get -o Acquire::Retries=3 install --allow-downgrades --yes --no-install-recommends 'python3=3.14.*' 'python3-venv=3.14.*'
/usr/bin/python3 -m venv .venv-docs
.venv-docs/bin/python -m pip install --disable-pip-version-check -r requirements-docs.txt
.venv-docs/bin/zensical serve --config-file zensical.toml
```

Bygg webbplatsen lokalt med `.venv-docs/bin/zensical build --config-file zensical.toml --strict --clean`. Pull requests som ändrar dokumentationssökvägar bygger webbplatsen; pushar till `main` publicerar den på GitHub Pages.
