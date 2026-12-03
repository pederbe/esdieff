# Test values against a model

Check single values against a model, generate boundary and invalid values for
tests, and check a log of recorded values in one run. You need the
`thermostat.sdf.json` model from
[Install and try a model](../getting-started/README.md), whose `targetTemperature`
accepts 5 to 30 °C in half-degree steps.

## Check one sample

A **sample** is one JSON value for one definition. Save `21.5` in `comfortable.json` and check it against the target temperature. `--kind property` and `--pointer` select the definition, and the trailing argument supplies the model file:

<pre class="terminal"><code><span class="p">$</span> esdieff sample --document thermostat.sdf.json --kind property --pointer /sdfObject/Thermostat/sdfProperty/targetTemperature --sample comfortable.json thermostat.sdf.json
<b><span class="g">✔ </span></b><span class="m">Sample</span> 2: <b><span class="g">admitted</span></b> · context available
<span class="m">Sample input:</span> "comfortable.json" (source 2)
<span class="m">Model:</span> "thermostat.sdf.json" (source 1)
Selected property in model 1 at "/sdfObject/Thermostat/sdfProperty/targetTemperature"
<b><span class="g">✔ </span></b><b><span class="h">Run:</span></b> <b><span class="g">passed</span></b>
<span class="m">Complete:</span> true
<span class="m">Errors:</span> 0 · <span class="m">warnings:</span> 0 · <span class="m">notices:</span> 0 · <span class="m">incomplete checks:</span> 0
<span class="m">Scope:</span> selected
<span class="m">Recorded RFC 9880 model coverage:</span> partial
...
</code></pre>

`Sample 2: admitted` is the verdict on the value. `Run` and `Complete` describe the whole check. The input filenames identify the sample and model. Now save `35` as `too-hot.json`:

<pre class="terminal"><code><span class="p">$</span> esdieff sample --document thermostat.sdf.json --kind property --pointer /sdfObject/Thermostat/sdfProperty/targetTemperature --sample too-hot.json thermostat.sdf.json
<b><span class="r">✗ </span></b><span class="m">Sample</span> 2: <b><span class="r">rejected</span></b> · context available
<span class="m">Sample input:</span> "too-hot.json" (source 2)
<span class="m">Model:</span> "thermostat.sdf.json" (source 1)
Selected property in model 1 at "/sdfObject/Thermostat/sdfProperty/targetTemperature"
<b><span class="r">✗ </span></b><b><span class="h">Run:</span></b> <b><span class="r">failed</span></b>
<span class="m">Complete:</span> true
<span class="m">Errors:</span> <b><span class="r">1</span></b> · <span class="m">warnings:</span> 0 · <span class="m">notices:</span> 0 · <span class="m">incomplete checks:</span> 0
<span class="m">Scope:</span> selected
<span class="m">Recorded RFC 9880 model coverage:</span> partial

<b><span class="r">✗ error</span></b> sample.bound: Sample violates an exact numerical bound
<span class="m">Input:</span> "too-hot.json" (source 2)
source 2 "" bytes 0..2
  related effective 1 "/sdfObject/Thermostat/sdfProperty/targetTemperature/maximum"
  related source 1 "/sdfObject/Thermostat/sdfProperty/targetTemperature/maximum" bytes 604..606

<span class="m">Diagnostic details omitted:</span> 0
...
</code></pre>

The reports are trimmed to the lines about the sample. Findings appear before the technical details. A rejected sample is a failed check with exit status 1, and the finding shows where the broken rule is defined. A run can fail while the sample's admission is undetermined, for example when its JSON is malformed. A definite rejection can also coexist with unfinished checks, shown as `Complete: false`. The other kinds are `data` for an `sdfData` definition, `action_input`, `action_output` and `event_output`, which select the data an action or event carries, and `context` for non-interactive metadata under an Object or Thing. Follow the [Context value example](../context-contract.md#check-context-values) to check a simple asset tag and compound location data. Numbers compare exactly, so `30.0` and `30` are the same value and `0.1` is never rounded.

## Generate representative test values

`esdieff generate` builds values from the model's rules, so your tests get expectations without hand-written payloads. Select one definition with `--kind` and `--pointer`, or leave them out to cover every property, action and event in the document:

<pre class="terminal"><code><span class="p">$</span> esdieff generate --document thermostat.sdf.json --kind property --pointer /sdfObject/Thermostat/sdfProperty/targetTemperature thermostat.sdf.json
<b><span class="g">✔ </span></b><b><span class="h">Generated values</span></b> esdieff.generation/3: <b><span class="g">passed</span></b>
<span class="m">Model:</span> "thermostat.sdf.json" (source 1)
Selection: property at "/sdfObject/Thermostat/sdfProperty/targetTemperature"
<span class="m">Values:</span> <b><span class="g">2 admitted</span></b> · <b><span class="r">8 rejected</span></b> · 0 undetermined
<span class="m">Descriptions:</span> 1
Corpus evidence counts kept values, not constraints or individual Choice alternatives. Complete generation does not imply complete constraint coverage.

<b><span class="g">✔ </span></b><b><span class="h">property /sdfObject/Thermostat/sdfProperty/targetTemperature</span></b>: <b><span class="g">complete</span></b>
  <span class="m">Corpus evidence:</span> 0 other admitted examples, 2 admitted boundary candidates, 7 rejected outside candidates, 1 other rejected candidates, 0 undetermined
  <b><span class="r">rejected    </span></b> null          null (sample.null) [rejected_candidate]
  <b><span class="g">admitted    </span></b> minimum       5 [admitted_boundary]
  <b><span class="g">admitted    </span></b> maximum       30 [admitted_boundary]
  <b><span class="r">rejected    </span></b> below_minimum 4 (sample.bound) [rejected_outside]
  <b><span class="r">rejected    </span></b> above_maximum 31 (sample.bound) [rejected_outside]
  <b><span class="r">rejected    </span></b> not_multiple  5.25 (sample.multiple) [rejected_outside]
  <b><span class="r">rejected    </span></b> wrong_type    "" (sample.type) [rejected_outside]
  <b><span class="r">rejected    </span></b> wrong_type    true (sample.type) [rejected_outside]
  <b><span class="r">rejected    </span></b> wrong_type    {} (sample.type) [rejected_outside]
  <b><span class="r">rejected    </span></b> wrong_type    [] (sample.type) [rejected_outside]
</code></pre>

Each value aims at one **target**, named in the middle column: the two bounds, a value just outside each, a value off the step, and one wrong type of each kind. Esdieff then checks every value against the model, and the first column is the result of that check, not the intention. The two agree here, but a model that allows null would list the `null` target as admitted. For a map, generation also builds a value missing each required entry, and a wrong value for each entry, as the full thermostat output in the getting-started guide shows for the `configure` action.

The **corpus evidence** summary counts retained candidates by what they establish.
Here both boundary candidates are admitted. A pattern could reject a length
boundary candidate, leaving it under `rejected_candidate` instead. Complete
generation does not promise an admitted example for every constraint or Choice
alternative. See [corpus evidence](../generation-contract.md#corpus-evidence)
for the categories and their limits.

For non-interactive metadata, select `--kind context` and its `sdfContext` pointer. Context requires explicit selection and uses the same value-checking rules, including unresolved nullability when `nullable` is absent. The [Context round trip](../context-contract.md#generate-and-replay-context-vectors) shows generation and offline replay with inherited and refined constraints.

Generation uses fixed target and candidate ordering within its supported meanings
and processing limits. Pattern deadlines can leave work unfinished. Generated
values are representative tests rather than exhaustive coverage of every rule
or possible value. Save settled values as test vectors with `--format jsonl`,
which writes one JSON object per line and omits undetermined candidates:

<pre class="terminal"><code><span class="p">$</span> esdieff generate --document thermostat.sdf.json --kind property --pointer /sdfObject/Thermostat/sdfProperty/targetTemperature --format jsonl thermostat.sdf.json &gt; vectors.jsonl
<span class="p">$</span> head -3 vectors.jsonl
{"kind":"property","pointer":"/sdfObject/Thermostat/sdfProperty/targetTemperature","value":null,"expected":"rejected","label":"null"}
{"kind":"property","pointer":"/sdfObject/Thermostat/sdfProperty/targetTemperature","value":5,"expected":"admitted","label":"minimum"}
{"kind":"property","pointer":"/sdfObject/Thermostat/sdfProperty/targetTemperature","value":30,"expected":"admitted","label":"maximum"}
</code></pre>

Each line carries the selector, the value and its settled result as `expected`. Feed the values to the device or app under test and assert that it accepts the admitted ones and refuses the rejected ones. `--format json` gives the same values inside the full report. The [generation contract](../generation-contract.md) lists every target.

A generation exit status of 3 means the JSON Lines file can be partial or empty.
Run the same request without `--format jsonl` to read the retained reason. For
example, the device from [Supply the files a model needs](inspect-and-check.md#supply-the-files-a-model-needs)
cannot generate its reading without the shared types file:

<pre class="terminal"><code><span class="p">$</span> esdieff generate --document device.sdf.json --kind property --pointer /sdfObject/Sensor/sdfProperty/reading device.sdf.json
<b><span class="y">⚠ </span></b><b><span class="h">Generated values</span></b> esdieff.generation/3: <b><span class="y">undetermined</span></b>
<span class="m">Model:</span> "device.sdf.json" (source 1)
Selection: property at "/sdfObject/Sensor/sdfProperty/reading"
<span class="m">Values:</span> 0 admitted · 0 rejected · 0 undetermined
<span class="m">Descriptions:</span> 1
Corpus evidence counts kept values, not constraints or individual Choice alternatives. Complete generation does not imply complete constraint coverage.

<b><span class="y">⚠ </span></b><b><span class="h">property /sdfObject/Sensor/sdfProperty/reading</span></b>: <b><span class="y">unavailable</span></b>
  Reason: supplied global target unavailable
  <span class="m">Corpus evidence:</span> 0 other admitted examples, 0 admitted boundary candidates, 0 rejected outside candidates, 0 other rejected candidates, 0 undetermined
  No admitted example was retained. This does not prove the description admits no value.
...
</code></pre>

Supply `types.sdf.json` as another input and regenerate the vectors. In a Bash
script, replay only after generation passes:

```bash
esdieff generate --document thermostat.sdf.json --format jsonl thermostat.sdf.json > model-vectors.jsonl &&
esdieff trace --document thermostat.sdf.json --trace model-vectors.jsonl thermostat.sdf.json
```

The combined command retains generation's failing exit status and skips replay
if generation does not complete.

## Check a log of recorded values

`esdieff trace` checks a **recorded trace**, a JSON Lines file of values your device or app actually produced, in one run. Each line names a definition the way the generated vectors do, carries the value and may say what you expected. Save this as `readings.jsonl`:

```json
{"kind":"property","pointer":"/sdfObject/Thermostat/sdfProperty/targetTemperature","value":21.5,"label":"evening"}
{"kind":"property","pointer":"/sdfObject/Thermostat/sdfProperty/targetTemperature","value":21.3,"label":"app bug"}
{"kind":"property","pointer":"/sdfObject/Thermostat/sdfProperty/currentTemperature","value":null,"label":"sensor offline"}
{"kind":"action_input","pointer":"/sdfObject/Thermostat/sdfAction/configure","value":{"targetTemperature":31,"mode":"heat"}}
{"kind":"event_output","pointer":"/sdfObject/Thermostat/sdfEvent/alarm","value":{"temperature":85,"reason":"overheat"},"expected":"rejected"}
```

<pre class="terminal"><code><span class="p">$</span> esdieff trace --document thermostat.sdf.json --trace readings.jsonl thermostat.sdf.json
<b><span class="r">✗ </span></b><b><span class="h">Recorded trace</span></b> esdieff.trace/1: <b><span class="r">failed</span></b>
<span class="m">Trace input:</span> "readings.jsonl" (source 2)
<span class="m">Model:</span> "thermostat.sdf.json" (source 1)
<span class="m">Entries:</span> <b><span class="g">3 passed</span></b> · <b><span class="r">2 failed</span></b> · 0 undetermined
<span class="m">Admissions:</span> 2 admitted · 3 rejected · 0 undetermined
A rejected value counts as a passed entry only when rejection was expected.

<b><span class="r">✗ </span></b>line 2 property "/sdfObject/Thermostat/sdfProperty/targetTemperature": <b><span class="r">failed</span></b>
  label "app bug"
  admission rejected
  <b><span class="r">✗ error</span></b> sample.multiple at "/value" bytes 206..210: Sample is not an exact multiple of the positive step
    Model rule: "multipleOf"
    related effective 1 "/sdfObject/Thermostat/sdfProperty/targetTemperature/multipleOf"
    related source 1 "thermostat.sdf.json" "/sdfObject/Thermostat/sdfProperty/targetTemperature/multipleOf" bytes 632..635

<b><span class="r">✗ </span></b>line 4 action_input "/sdfObject/Thermostat/sdfAction/configure": <b><span class="r">failed</span></b>
  admission rejected
  <b><span class="r">✗ error</span></b> sample.bound at "/value/targetTemperature" bytes 459..461: Sample violates an exact numerical bound
    Model rule: "maximum"
    related effective 1 "/sdfObject/Thermostat/sdfAction/configure/sdfInputData/properties/targetTemperature/maximum"
    related source 1 "thermostat.sdf.json" "/sdfObject/Thermostat/sdfAction/configure/sdfInputData/properties/targetTemperature/maximum" bytes 1100..1102
</code></pre>

Only the failed lines are listed here, each with its line number, the byte range
in the trace file, the rule it broke and that rule's location in the model. Line 1 passed because 21.5 is admitted.
Line 3 passed because the current temperature is nullable. Line 5 passed too:
the alarm's temperature of 85 is above its maximum of 80, and the line expected
rejection. Lines 2 and 4 failed because their omitted `expected` members default
to admitted, while the actual values were rejected. Undetermined entries are
also listed when present.

Each line is checked on its own, so one malformed line fails only itself. A line
whose value could not be checked is marked `value not checked` and counted under
`Values not checked`. This is separate from an undetermined admission, where the
value was checked but the result could not be settled. The
model is composed once, and each entry has its own Sample-value checking
allowance. File-size and entry-count limits bound the trace as a whole. The
report keeps aggregate counts even when individual entry details do not fit.
The [trace contract](../trace-contract.md) describes the line format and limits.

## Replay generated vectors against a new revision

Generated vectors are a recorded trace, so `esdieff trace` replays them. With the
same supported meanings and enough processing allowance, their settled
admissions match the recorded expectations. This thermostat replay passes:

<pre class="terminal"><code><span class="p">$</span> esdieff trace --document thermostat.sdf.json --trace vectors.jsonl thermostat.sdf.json
<b><span class="g">✔ </span></b><b><span class="h">Recorded trace</span></b> esdieff.trace/1: <b><span class="g">passed</span></b>
<span class="m">Trace input:</span> "vectors.jsonl" (source 2)
<span class="m">Model:</span> "thermostat.sdf.json" (source 1)
<span class="m">Entries:</span> <b><span class="g">10 passed</span></b> · 0 failed · 0 undetermined
<span class="m">Admissions:</span> 2 admitted · 8 rejected · 0 undetermined
A rejected value counts as a passed entry only when rejection was expected.
</code></pre>

Create a revision that raises the maximum to 35 and drops the half-degree step:

```sh
sed 's/"maximum": 30/"maximum": 35/g; s/"multipleOf": 0.5, //g' thermostat.sdf.json > revised.sdf.json
```

Against this revision, the vectors whose settled admission changed fail:

<pre class="terminal"><code><span class="p">$</span> esdieff trace --document revised.sdf.json --trace vectors.jsonl revised.sdf.json
<b><span class="r">✗ </span></b><b><span class="h">Recorded trace</span></b> esdieff.trace/1: <b><span class="r">failed</span></b>
<span class="m">Trace input:</span> "vectors.jsonl" (source 2)
<span class="m">Model:</span> "revised.sdf.json" (source 1)
<span class="m">Entries:</span> <b><span class="g">8 passed</span></b> · <b><span class="r">2 failed</span></b> · 0 undetermined
<span class="m">Admissions:</span> 4 admitted · 6 rejected · 0 undetermined
A rejected value counts as a passed entry only when rejection was expected.

<b><span class="r">✗ </span></b>line 5 property "/sdfObject/Thermostat/sdfProperty/targetTemperature": <b><span class="r">failed</span></b>
  label "above_maximum"
  admission admitted, expected rejected
  <b><span class="r">✗ error</span></b> trace.expected at "/expected" bytes 648..658: The definite admission differs from the Expected admission

<b><span class="r">✗ </span></b>line 6 property "/sdfObject/Thermostat/sdfProperty/targetTemperature": <b><span class="r">failed</span></b>
  label "not_multiple"
  admission admitted, expected rejected
  <b><span class="r">✗ error</span></b> trace.expected at "/expected" bytes 791..801: The definite admission differs from the Expected admission
</code></pre>

This is a quick way to see what a model change does to values you already rely on. [Compare two revisions](revision-comparison.md) explains the same change from the app's point of view, and [Repeat checks and share reports](checks-and-reports.md) saves sample checks in a plan to run again.
