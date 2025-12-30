# Certus Renaming Tool
A simple utility to automatically rename csv files based on a list.

## Usage
Create a test list with the extension `.yml` or `.yaml`. See details below

Run `certus-renamer` from the command line. You can give the test list as an argument, or, if it's the only yaml file in the directory, it will pick it by default.
```
$ certus-renamer test_list.yaml
```
It will then create a structure that looks like this:
```
.
├── SN06_right
│   ├── digitisation
│   │   ├── tibia lateral.csv
│   │   └── tibia medial.csv
│   └── Native
│       ├── Anterior.csv
│       └── Posterior.csv
└── SN08_right
    ├── digitisation
    └── Native
        └── anterior.csv
```

## Recording list basic structure

Generally lists look like:
```yaml
- name: tibia lateral
  specimen: SN06
  digitisation: true
  side: right
- name: tibia medial
  digitisation: true
- name: Anterior
  state: Native
- name: Posterior
- name: Valgus
```

lines beginning with `- name` indicate a new recording.
Information missing from one line is copied over from the previous line, so in the first section you can define all the properties for the specimen and then just add a long list of
```yaml
- name: anterior
- name: posterior
- name: valgus
- name: SPS
#...
```

## Flags
The following flags are available for every entry:
```yaml
- name: new filename # Either loading condition (anterior) or digitisation landmark (tibia medial)
  specimen: my_specimen # AA01, etc
  side: right # right or left
  state: my_state # native, aclr, letr, etc
  digitisation: false # Is this recording a digitisation?
```

by default, `digitisation` is set to `false`. All digitisation recordings must have this set to true. if digitisation is set to true, a `state` is not necessary. 

The first entry should include `specimen` and `side`, which is propagated to all other entries until it finds a new definition.

## Multiple digitisations
If performing multiple digitisations per specimen, give the specimens different names. e.g.,

```yaml
- name: tibia lateral
  specimen: SN06         # <=====
  digitisation: true
  state: Native
  side: right
- name: tibia lateral
  specimen: SN06_2         # <=====
  digitisation: true
  state: ACLR
  side: right
```
This will create a different specimen folder for each digitisation, which is ideal. The optical tracking code is able to ignores the `_2` and treat both as the same specimen.
