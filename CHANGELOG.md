# Changelog

What changed for people using Shrieker, newest first. Code-only work stays in the git history. The format follows [Keep a Changelog](https://keepachangelog.com/en/1.1.0/) and versions follow [SemVer](https://semver.org).

## [Unreleased]

## [0.3.0] - 2026-12-17

### Added

- A Blend knob beside Chirp, to mix the feedback in with your dry guitar instead of all or nothing. It sits outside the presets, so stepping through them keeps your blend.
- Install it on macOS with Homebrew: `brew install --cask starzonmyarmz/tap/shrieker`, or every plugin at once with the `starzonmyarmz/tap/audio-plugins` cask. The cask clears the quarantine flag, so your DAW loads it without the Terminal step.

### Fixed

- With Hang on, the feedback now fades out over Hang Time even when your pickups hiss. Before, the hiss could keep it hanging forever.

## [0.2.0] - 2026-11-30

### Added

- A Hang switch that puts the feedback in the gaps, like it is on a real amp: stop playing and it blooms in and keeps going on the last note, then fades away over the Hang Time knob's 0.5 to 20 seconds. Pick again and it chokes back. Wall of Amps and Whistle now hang.

### Changed

- The spark follows what the feedback is doing, not just how loud it is. Faint feedback throws short sparks from each electrode that don't meet, and loud feedback bridges the gap with a thicker, wilder bolt. Each pitch fighting for control gets its own arc, and every chirp makes it strike.
- The presets live in one glowing window with ◀ ▶ buttons to step through them, instead of a row of keys. It reads Custom once you move a control off a preset.
- Drive and Tone are gone. Mess now drives the feedback harder and darkens it as you turn it up, and the tone follows the pitch the feedback screams on, so high harmonics stay bright. Projects saved with older versions lose their Drive and Tone settings.

### Fixed

- The pedal casts a drop shadow in a slightly larger window, like the other plugins.

## [0.1.0] - 2026-11-25

### Added

- Feedback that follows the note you hold and swells in like a cranked amp, with knobs to pick the harmonic it screams on, make it chirp, squabble between pitches or fall apart, and choke it when you pick.
- Eight presets above the knobs, from a clean Simple Howl to Mathcore Mess and Broken Cable. Loading one leaves the footswitch alone.
- A safety-yellow high-voltage pedal to play it from, with a spark between brass electrodes that flares and dies with the feedback you're hearing.
