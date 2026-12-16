# Documentation

The project documentation is built with [Zensical](https://zensical.org/), installed from PyPI into the repository-local `.venv-docs/`. Python and venv come from Ubuntu APT; Zensical and its fully pinned Python dependencies are the documented exception.

These instructions target Ubuntu 26.04 LTS, which provides Python 3.14 through APT.

```sh
sudo apt-get -o Acquire::Retries=3 install --allow-downgrades --yes --no-install-recommends 'python3=3.14.*' 'python3-venv=3.14.*'
/usr/bin/python3 -m venv .venv-docs
.venv-docs/bin/python -m pip install --disable-pip-version-check -r requirements-docs.txt
.venv-docs/bin/zensical serve --config-file zensical.toml
```

Build the site locally with `.venv-docs/bin/zensical build --config-file zensical.toml --strict --clean`. Pull requests that change documentation paths build the site; pushes to `main` deploy it to GitHub Pages.
