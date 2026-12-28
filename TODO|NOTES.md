TODO:
 - X Lexer that converts sitelen lasina to sitelen UCSUR for font drawing and compilation speed when testing
 - X Convert my svgs to a font for UCSUR (I think this will improve speed)
 - X Pair my font with a sitelen lasina font
 - Add multi-page support
 - Add support for different text sizes
 - Add support for background highlighting and changing text color
 - Inside single quotes it seems to ignore newlines
 - Add alignment options
 - Fix the cartouches glitching out or smth
 - add smth like a add new button "pali sin"

Possibly add: (Put it into generally add when you want to. These are ideas)
 - Keyword rotate for when a glyph should be rotated when stacked or nested
 - Functionality to stack glyphs
 - Add autocomplete
 - Edventually replace the direct insertion of glyphs with overlays of another font which is just smaller (it could also be used for subscript and superscript)
 - While writing sitelen pona show sitelen lasina with yellow highlight to show it's unfinished

Do NOT Add:
 - ANY of the u words (pu, ku, etc...)

For people editing the font:
sudo apt install fontforge
fontforge -lang=py -script make_font.py

Dependencies yet to install in workflow:
