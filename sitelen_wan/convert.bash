for file in *.svg ..svg; do
  inkscape "$file" --export-plain-svg --export-type=svg --export-filename="plain_svgs/$file"
done
