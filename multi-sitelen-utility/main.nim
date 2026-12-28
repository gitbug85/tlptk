import std/tables

proc addAll[K, V](t: var Table[K, V], keys: openArray[K], val: V) =
  for k in keys:
    t[k] = val

var dict = initTable[string, string]()
# Latin Alphabet, Katakana, Russian/cyrillic in general
dict.addAll(["a", "ア", "a"], "a")

echo dict["a"]  # Outputs: a
