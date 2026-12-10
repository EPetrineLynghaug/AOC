# **AOC**

Mine løsninger på [Advent of Code](https://adventofcode.com), skrevet i ren Rust.

## 2026

```text
  -    _||    -   __       - ///////  ///////// #
      /__\       /__\   -   ///////  ///////// #@   1 **
.--_T |_n|  /\   |_n|      ///////  ///////// ###
'o-OO\IIIII/__\IIIIIIIIIIIIIIIIIIIIIIIIIIIIIII/##
||_     *  |n_|      -     ////////// ____ ###H##
/__\    |         -    -  ////////// /|XX|\ ##H##   2 **
|_n|     /\    ________  //////////  |_[]_| #@H@#
        /__\  |        |  -       ###@####@###H##
        |__|  |_n_[]_[]|    - \IIIIIIIIIIIIIII\##
                        - []  H  #######@###@###@   3 **
   -     IIIIIIIIIIII/ - [][] H [] #@#####  ..  .
        -        -   H  []    H  .''''''...'  ''   10 **
-  ____      -       H [][]   H  ====  ~    ~   ~
  /____\  \IIIIIIIIII\ ... [] H .' ~     ~    ~     4 **
  |n_L-|  H  .'''..''.' - '.  H '..... ~ .''.  .'
          H '.  -    -   -.'  /IIIII/ ''' .  ''     9 **
  /\  /\  H   ''. -  ...'' |\|\|\|| H  ___|_    /
 /  \/  \ H   .' -.''   -  |_____n| H  \___/   /    5 **
/ [] \.'' H .'   .'  /~\      -     H   | |   / /
 /\'.'/\  H '...' - /'  \  -     -  H   | |  /      8 **
/  \ /  \ /III/\III/  .' \IIIIIIIIII\   | | / / /
 /\ /    \ /\/  \ / '   . \        -       /   /    6 **
/  \ /\   /  \   /.  '    .\   -       -  / / /
    /  \ /    \. '  . ' x  .' .   -      /   /      7 **
```

⭐ **20 stjerner**

| Dag | Oppgave | Del 1 | Del 2 |
| :-: | ------- | :---: | :---: |
| 1 | [Dusty Shed](https://adventofcode.com/2026/day/1) | ⭐ | ⭐ |
| 2 | [Fulminating Farmland](https://adventofcode.com/2026/day/2) | ⭐ | ⭐ |
| 3 | [Foggy Forest](https://adventofcode.com/2026/day/3) | ⭐ | ⭐ |
| 4 | [Perilous Pier](https://adventofcode.com/2026/day/4) | ⭐ | ⭐ |
| 5 | [Rhythmic Factory](https://adventofcode.com/2026/day/5) | ⭐ | ⭐ |
| 6 | [Obscured Airfield](https://adventofcode.com/2026/day/6) | ⭐ | ⭐ |
| 7 | [Lava Flows](https://adventofcode.com/2026/day/7) | ⭐ | ⭐ |
| 8 | [Word Pass](https://adventofcode.com/2026/day/8) | ⭐ | ⭐ |
| 9 | [Peaceful Parlor](https://adventofcode.com/2026/day/9) | ⭐ | ⭐ |
| 10 | [Icy Expanse](https://adventofcode.com/2026/day/10) | ⭐ | ⭐ |

## Oppsett

- Hver dag er sin egen Cargo-crate i `<år>/days/day-N/`, kopiert fra malen `day-mal`.
- Rust edition 2024, med [`nom`](https://crates.io/crates/nom) til parsing og [`colored`](https://crates.io/crates/colored) til utskrift. Dag 7 bruker [`num-rational`](https://crates.io/crates/num-rational) for eksakte brøker.
- Inputen min ligger ikke i repoet (Advent of Code ber om at den ikke deles). Legg din egen i `input.txt` i mappa for dagen.

```sh
cd 2026/days/day-1
cargo test   # eksemplene fra oppgaven
cargo run    # svarene på din input
```
