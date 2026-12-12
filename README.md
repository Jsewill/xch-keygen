# xch-keygen

A very simple cli tool for offline generation of BLS keys (read "wallet(s)") for use with the chia-blockchain. It derives all the chia things, including hardened addresses.

## Usage

```shell
./xch-keygen [FILE | -p [--show-phrase]] [-w <num_words>] [-a <num_addresses>] [-o <offset>] [-s <skip> | -r [-m <max>]] [-q] [-e <app_name>... [--export-hot]] [--enable-naming]
```

With no mnemonic, the program generates a new 24-word phrase. Use `-w 12` for 12 words.
By default, the output includes the mnemonic and private keys. Keep that output private.

## Examples

Generate a wallet with ten hardened and ten unhardened addresses at indices 0 through 9.

```shell
./xch-keygen
```

Generate a wallet using every third index starting at 0 (skipping 2).

```shell
./xch-keygen -s 2
```

Choose three distinct indices from 379 through 999 and print them in ascending order.

```shell
./xch-keygen -a 3 -o 379 -r -m 1000
```

`-o` sets the first eligible index and `-m` sets the exclusive upper bound.
For the selection to vary, set `-m` above the offset plus the address count.
With no `-m` or a smaller range, `-r` uses every consecutive index needed to fill the request.
For example, `-a 3 -o 379 -r` always uses 379, 380 and 381.

### Derive a wallet from an existing mnemonic

Use `-p` to enter a phrase with terminal echo disabled. Add `--show-phrase` to see
what you type. This setting only affects entry. Use `-q` to suppress wallet output.
An empty prompt, an empty or unreadable file, or an invalid phrase stops the program
before it generates or exports a wallet.

```shell
./xch-keygen -p
```

Read a phrase from a pipe, through Bash process substitution, or from a file.

```shell
cat mnemonic.txt | ./xch-keygen
./xch-keygen <(cat mnemonic.txt)
./xch-keygen mnemonic.txt
```

### Exporting

`-e` requires at least one destination. By default, each wallet receives only the
master public key. With `--export-hot`, each destination receives the mnemonic.
The program attempts each requested export and reports failures on stderr.
If any export fails, it exits with a nonzero status. Other exports may have succeeded.
Unless you use `-q`, wallet details still go to stdout so you can save the recovery phrase.

Chia exports check that the daemon presents the certificate in
`~/.chia/mainnet/config/ssl/daemon/private_daemon.crt`. The Sage client
does not verify the server certificate. Only use Sage hot exports with a trusted local service.

Sage derives unhardened addresses for public keys. With `--export-hot`, it also
derives hardened addresses. Sage 0.13.1 accepts 12- or 24-word mnemonics.
In both modes, Sage derives every index from zero through the highest selected
index. Large offsets can make the import slow, and Sage cannot include index
`4294967295`.

Export the public key to Sage with a fingerprint-derived label.

```shell
./xch-keygen -e sage --enable-naming
```

Export the mnemonic to Sage.

```shell
./xch-keygen -e sage --export-hot
```

Export the public key to the Chia reference wallet.

```shell
./xch-keygen -e chia
```

To export a public key quietly, supply an existing mnemonic. The program rejects
a new public-only export with `-q` because you would have no copy of the recovery
phrase. To generate a new wallet quietly, explicitly export its mnemonic with
`--export-hot` and check that the export succeeded.

```shell
./xch-keygen -p -q -e chia
./xch-keygen mnemonic.txt -q -e chia
```

Export the mnemonic to both wallets.

```shell
./xch-keygen -e sage chia --export-hot
```

### Scripting

Use `shuf` to choose six random starting offsets between 317 and 5002. Generate a
wallet at each offset with three consecutive indices and write it to the current directory.

```shell
for i in $(shuf -i 317-5002 -n 6 | sort -u); do \
    ./xch-keygen -a 3 -o $i > xch-keygen-$(shuf -n 1 /usr/share/dict/words | awk '{print tolower($0)}').txt; \
done
```

## Building From Source

Install [stable Rust](https://www.rust-lang.org/tools/install) and a C/C++ toolchain
with C++20 support. The locked dependencies require at least Rust 1.90.

```shell
git clone https://github.com/Jsewill/xch-keygen.git
cd xch-keygen
cargo build --release
```

## Acknowledgements

Thanks to [scrutinously](https://github.com/scrutinously) and https://github.com/scrutinously/key-generator for the inspiration.
