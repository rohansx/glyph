# skill eval harness

manual evaluation set for the claude code skill shipped with glyph. the goal: confirm claude reaches for the right structure when given a doc-generation prompt.

## scoring

for each prompt, mark pass/fail on:
- did claude write the expected files?
- is visual count within the expected range?
- did claude run `glyph render` afterward?
- does the markdown follow prose rules (no embedded json/html)?
- do prose explanations sit next to visual markers?

## thresholds

v0.1 ships when 4 of 5 prompts produce passing output.
iterate the SKILL.md (and add more reference prompts) when a prompt fails.

## how to run

1. open Claude Code in a temp directory
2. run `glyph init` to install the skill
3. paste each prompt from `prompts.json` into a fresh claude session
4. observe the files claude creates and the structure of any sidecar
5. record pass/fail per prompt

automation tooling is post-v1.
