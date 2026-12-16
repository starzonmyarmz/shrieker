# Shrieker

Guitar feedback that blooms, chirps, squabbles and jumps harmonics.

<img src="docs/shrieker.png" width="564" alt="Shrieker, a safety-yellow high-voltage pedal with a hazard-striped edge, a black oval badge with slanted Shrieker lettering over a red lightning stroke, a spark arcing between two brass electrodes above a small DANGER High Voltage plate, a glowing orange preset window between chrome arrow buttons, Bloom, Pitch, Squabble, Chirp, Mess, Choke, Level and Hang Time bakelite knobs, a smaller Blend knob beside Chirp, a chrome Hang toggle, a foil serial sticker above the lamp, and a chrome footswitch under a red jewel lamp">

A VST3 and CLAP plugin for macOS and Windows. It fakes the feedback you
get standing in front of a cranked amp: hold a note and a scream swells
in on one of its harmonics, then chirps, squabbles between pitches or
falls apart, as messy or as simple as you set it.

Put it before your amp or amp sim, so the amp breaks up the feedback the
way it would the real thing.

## How it works

1. A pitch tracker follows the note you're holding, on a downsampled
   copy of the input, so the dry guitar is never delayed.
2. Three loops, each a band-pass at a harmonic of that note feeding a
   soft clipper back into itself, ring in tune like a string in front of
   a loud speaker. Pitch picks the harmonic the main loop sits on.
3. An envelope follower listens to your playing. The feedback swells in
   while a note rings, picking ducks it by Choke, and muting the strings
   cuts it. Once it has fully bloomed it keeps going as the string
   decays.
4. Squabble lets the other two loops, on neighbouring harmonics, steal
   control. Chirp fires pitch swoops on picks and at random. Mess adds
   noise, drift, harder clipping and dropouts.
5. Drive and Tone shape the feedback on its way out, and Level mixes it
   in with the untouched dry guitar.

Everything runs one sample at a time, so the host's buffer size doesn't
change the sound. A lower buffer only cuts the delay you hear.

## Controls

| Control | Range | What it does |
|---|---|---|
| Bloom | 0.05–4 s | How long the feedback takes to swell in on a held note |
| Pitch | Root to 2 Oct + 5th | The harmonic it locks to: Root, Octave, Oct + 5th, 2 Oct, 2 Oct + 3rd or 2 Oct + 5th |
| Squabble | 0–100% | How hard neighbouring harmonics fight for control, and how often they flip |
| Chirp | 0–100% | How often pitch swoops fire and how far they reach, and how slowly the feedback slides between notes |
| Mess | 0–100% | Noise, drift and harder clipping in the loop, with random dropouts above 50% |
| Drive | 0–100% | How hard the feedback is distorted on the way out |
| Tone | 500 Hz–12 kHz | Low-pass on the feedback only |
| Choke | 0–100% | How much picking a note cuts the feedback before it blooms again |
| Level | 0–100% | Feedback volume, on top of the dry guitar |
| Stomp | On / Off | The footswitch. Off fades the feedback out and leaves the dry guitar untouched |

Drag a knob up or down (hold Shift for fine moves), scroll, or use the
arrow keys. Double-click a knob to reset it. Hover over a knob to see
its value. The spark between the electrodes flares with the feedback
you're hearing, and its shape follows Mess, Squabble and Chirp.

The preset keys set every knob but Stomp:

| Preset | Sound |
|---|---|
| Simple Howl | One clean, steady octave howl |
| Wall of Amps | A slow swell on the octave and fifth, a little unstable |
| Squabble | Harmonics fighting and flipping fast |
| Chirper | Lots of pitch swoops up at two octaves |
| Choke Stabs | Every pick cuts it, and it snaps back between stabs |
| Whistle | A high, thin, clean harmonic |
| Mathcore Mess | Everything up: fast bloom, squabbling, chirps and heavy mess |
| Broken Cable | Maximum mess, with dropouts and crackle |

## Tips

- Set Squabble, Chirp and Mess to 0 for one simple, steady howl, then
  bring them up until it misbehaves the way you want.
- Single notes and power chords track best. On dense chords it holds
  the last pitch it found clearly.
- Palm-mute to kill the feedback on cue.
- For stabby riffs, turn Choke up and Bloom down, so each pick cuts the
  feedback and it snaps right back.

## Installing

On macOS, with [Homebrew](https://brew.sh):

```sh
brew install --cask starzonmyarmz/tap/shrieker
```

The cask installs the VST3 and CLAP plugins and clears the quarantine
flag, so macOS lets your DAW load them. If you installed Shrieker from
the zip before, delete `Shrieker.vst3` and `Shrieker.clap` from
`~/Library/Audio/Plug-Ins` first: Homebrew won't install over them.

To install all of my plugins at once, trust the tap first, so Homebrew
can load each plugin's cask:

```sh
brew trust --tap starzonmyarmz/tap
brew install --cask starzonmyarmz/tap/audio-plugins
```

On Windows, or without Homebrew, download the zip from
[Releases](https://github.com/starzonmyarmz/shrieker/releases/latest)
and follow `INSTALL.txt` inside it. The plugin isn't signed or
notarized, so macOS may need `xattr -dr com.apple.quarantine` on it
first; `INSTALL.txt` has the exact command.

## Built with

- [nice-plug](https://codeberg.org/RustAudio/nice-plug), pinned to
  [a fork](https://github.com/starzonmyarmz/nice-plug/tree/patina) that
  adds `ActivateContext::gui_context()`.
- [League Gothic](https://github.com/theleagueof/league-gothic) by The
  League of Moveable Type, under the SIL Open Font License (`ui/fonts`).
- Started from
  [project-kit](https://github.com/starzonmyarmz/project-kit).
