import fontforge, os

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
# The layout in libs/svg assumes this split, and the SVG import position
# depends on it too.
font.ascent, font.descent = 800, 200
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
CODEPOINTS["."] = 0xF199C  # MIDDLE DOT (the file is "..svg")
# Cartouche pieces
CODEPOINTS["soto+pi+nimi+poki"] = 0xF1990  # START OF CARTOUCHE
CODEPOINTS["teje+pi+nimi+poki"] = 0xF1991  # END OF CARTOUCHE
CODEPOINTS["meso+pi+nimi+poki"] = 0xF1992  # COMBINING CARTOUCHE EXTENSION

# Every glyph was drawn inside the same square on the A4 page (the page is
# 210mm wide, and FontForge imports the 297mm page height as 1000 units).
# After importing, that square spans x 0..BOX_SIZE and y BOX_BOTTOM..BOX_BOTTOM+BOX_SIZE.
# All glyphs are scaled together so the square becomes the full em (ascent +
# descent), which keeps their sizes relative to each other: lili stays in the
# bottom half, suli fills the box, and so on.
BOX_SIZE = 210 * 1000 / 297
BOX_BOTTOM = -70.1
BOX_SCALE = EM / BOX_SIZE

# These words are drawn with a character the base font already has, instead
# of their SVG: the UCSUR codepoint gets a copy of that character's outline,
# centered in a full-width slot like every other glyph.
COPY_FROM_BASE = {"en": "+", "sama": "="}

# The registry has no digits, so 0-9 get codepoints in the ordinary private use
# area, drawn with the base font's digits. Keep DIGIT_BASE in sync with
# UCSUR_DIGITS_START in libs/svg/src/lex.rs.
DIGIT_BASE = 0xE100


def copy_from_base(code, glyph_name, character):
    """Gives `code` a copy of the base font's character, centered in a full-width slot."""
    source = font[ord(character)]
    g = font.createChar(code, glyph_name)
    g.addReference(source.glyphname)
    g.unlinkRef()  # turn the reference into a real copy of the outline
    xmin, _, xmax, _ = g.boundingBox()
    g.transform((1, 0, 0, 1, EM / 2 - (xmin + xmax) / 2, 0))
    g.width = EM


# Anything the registry doesn't cover goes in the ordinary private use area,
# so it still ends up in the font but can't collide with a registered glyph.
extra_code = 0xE000
unmapped = []

# os.listdir instead of glob: glob skips names starting with ".", like "..svg"
SVG_DIR = "sitelen_wan/plain_svgs"
for filename in sorted(f for f in os.listdir(SVG_DIR) if f.endswith(".svg")):
    path = os.path.join(SVG_DIR, filename)
    name = filename[:-4]

    if name == "_":  # the base font already has a real space
        continue

    if name in CODEPOINTS:
        code = CODEPOINTS[name]
    else:
        code = extra_code
        extra_code += 1
        unmapped.append(f"{name} -> U+{code:X}")

    glyph_name = "".join(c if c.isalnum() else "_" for c in name)

    if name in COPY_FROM_BASE:
        copy_from_base(code, glyph_name, COPY_FROM_BASE[name])
        continue

    g = font.createChar(code, glyph_name)
    g.importOutlines(path)

    # Same scale and offset for every glyph, so sizes and positions inside
    # the box are kept exactly as drawn. Box bottom-left goes to (0, -descent).
    k = BOX_SCALE
    g.transform((k, 0, 0, k, 0, -font.descent - BOX_BOTTOM * k))
    g.removeOverlap()
    g.width = EM

for digit in "0123456789":
    copy_from_base(DIGIT_BASE + int(digit), f"digit{digit}", digit)

font.generate("packed-tlptk.ttf")
print(f"{len(list(font.glyphs()))} glyphs written")
if unmapped:
    print("Not in the registry, placed in the private use area:")
    for line in unmapped:
        print("  " + line)
