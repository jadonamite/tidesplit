from setuptools import setup, find_packages

setup(
    name="tidesplit-sdk",
    version="0.1.0",
    packages=find_packages(),
    install_package_data=True,
    install_requires=[
        "stellar-sdk>=9.0.0",
    ],
)
