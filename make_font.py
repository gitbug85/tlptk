import fontforge, glob, os

# Codepoints follow the Under-ConScript Unicode Registry, sitelen pona block:
# https://sona.pona.la/wiki/Under-ConScript_Unicode_Registry

# Fonts from:
# https://fonts.google.com/selection

# To view:
# https://fontdrop.info/#/?darkmode=true

# The font that supplies the ordinary alphabet. Set its path here.
BASE_FONT = "./assets/fonts/Architects_Daughter/ArchitectsDaughter-Regular.ttf"

EM = 1000
font = fontforge.open(BASE_FONT)
font.encoding = "UnicodeFull"  # needed for codepoints above U+FFFF
font.em = EM  # rescales the existing letters to 1000 units
# Renamed because the original family name may be a Reserved Font Name
font.familyname = font.fullname = font.fontname = "PackedTLPTK"

# U+F1900 onwards, in registry order
UCSUR_WORDS = """
a akesi ala alasa ale anpa ante anu awen e en esun ijo ike ilo insa jaki jan
jelo jo kala kalama kama kasi ken kepeken kili kiwen ko kon kule kulupu kute
la lape laso lawa len lete li lili linja lipu loje lon luka lukin lupa ma mama
mani meli mi mije moku moli monsi mu mun musi mute nanpa nasa nasin nena ni
nimi noka o olin ona open pakala pali palisa pan pana pi pilin pimeja pini
pipi poka poki pona pu sama seli selo seme sewi sijelo sike sin sina sinpin
sitelen sona soweli suli suno supa suwi tan taso tawa telo tenpo toki tomo tu
unpa uta utala walo wan waso wawa weka wile namako kin oko kipisi leko
monsuta tonsi jasima kijetesantakalu soko meso epiku kokosila lanpan n
misikeke ku
""".split()
CODEPOINTS = {word: 0xF1900 + i for i, word in enumerate(UCSUR_WORDS)}

# U+F19A0 onwards: the rarer words
for i, word in enumerate("""
pake apeja majuna powe linluwi kiki su isipin kamalawala kapesi melome mijomi
misa nimisin nja oke omekapo puwa san taki te to unu usawi wa wuwojiti
yupekosi
""".split()):
    CODEPOINTS[word] = 0xF19A0 + i

# File names that differ from the registry name
CODEPOINTS["ali"] = CODEPOINTS["ale"]
CODEPOINTS["misike"] = CODEPOINTS["misikeke"]
CODEPOINTS["kije"] = CODEPOINTS["kijetesantakalu"]
CODEPOINTS["sewi*"] = 0xF198C  # ALTERNATE SEWI
# Cartouche pieces
CODEPOINTS["soto+pi+nimi+poki"] = 0xF1990  # START OF CARTOUCHE
CODEPOINTS["teje+pi+nimi+poki"] = 0xF1991  # END OF CARTOUCHE
CODEPOINTS["meso+pi+nimi+poki"] = 0xF1992  # COMBINING CARTOUCHE EXTENSION

# Anything the registry doesn't cover goes in the ordinary private use area,
# so it still ends up in the font but can't collide with a registered glyph.
extra_code = 0xE000
unmapped = []

for path in sorted(glob.glob("sitelen_wan/plain_svgs/*.svg")):
    name = os.path.basename(path)[:-4]

    if name == "_":  # the base font already has a real space
        continue

    if name in CODEPOINTS:
        code = CODEPOINTS[name]
    else:
        code = extra_code
        extra_code += 1
        unmapped.append(f"{name} -> U+{code:X}")

    glyph_name = "".join(c if c.isalnum() else "_" for c in name)
    g = font.createChar(code, glyph_name)
    g.importOutlines(path)

    # SVGs are A4 pages with the symbol somewhere on them,
    # so crop to the drawing and fit it into the em box.
    xmin, ymin, xmax, ymax = g.boundingBox()
    w, h = xmax - xmin, ymax - ymin
    if w > 0 and h > 0:
        k = 700 / max(w, h)
        g.transform((k, 0, 0, k, -xmin * k + 50, -ymin * k + 50))
    g.removeOverlap()
    g.width = EM

font.generate("packed-tlptk.ttf")
print(f"{len(list(font.glyphs()))} glyphs written")
if unmapped:
    print("Not in the registry, placed in the private use area:")
    for line in unmapped:
        print("  " + line)
