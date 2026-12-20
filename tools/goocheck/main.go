// Command goocheck reads an Elegoo .goo file and checks that it is fit to print.
//
// It is a second implementation of the format, separate from the code that writes the file,
// so a mistake in one is caught by the other.
//
//	goocheck [-islands] [-layer N] [-png out.png] file.goo
//
// Exit status 0 when every check passes, 1 otherwise.
package main

import (
	"bufio"
	"encoding/binary"
	"errors"
	"flag"
	"fmt"
	"image"
	"image/png"
	"io"
	"math"
	"os"
)

const (
	headerSize   = 195477
	smallPreview = 116
	bigPreview   = 290
)

var (
	magic  = [8]byte{0x07, 0x00, 0x00, 0x00, 0x44, 0x4C, 0x50, 0x00}
	ending = [11]byte{0x00, 0x00, 0x00, 0x07, 0x00, 0x00, 0x00, 0x44, 0x4C, 0x50, 0x00}
)

// reader reads big-endian values and counts the bytes that went by.
type reader struct {
	r   io.Reader
	pos int64
}

func (r *reader) bytes(n int) ([]byte, error) {
	b := make([]byte, n)
	if _, err := io.ReadFull(r.r, b); err != nil {
		return nil, err
	}
	r.pos += int64(n)
	return b, nil
}

func (r *reader) u8() (uint8, error) {
	b, err := r.bytes(1)
	if err != nil {
		return 0, err
	}
	return b[0], nil
}

func (r *reader) u16() (uint16, error) {
	b, err := r.bytes(2)
	if err != nil {
		return 0, err
	}
	return binary.BigEndian.Uint16(b), nil
}

func (r *reader) i32() (int32, error) {
	b, err := r.bytes(4)
	if err != nil {
		return 0, err
	}
	return int32(binary.BigEndian.Uint32(b)), nil
}

func (r *reader) f32() (float32, error) {
	b, err := r.bytes(4)
	if err != nil {
		return 0, err
	}
	return math.Float32frombits(binary.BigEndian.Uint32(b)), nil
}

func (r *reader) text(n int) (string, error) {
	b, err := r.bytes(n)
	if err != nil {
		return "", err
	}
	for i, c := range b {
		if c == 0 {
			return string(b[:i]), nil
		}
	}
	return string(b), nil
}

func (r *reader) crlf(what string) error {
	b, err := r.bytes(2)
	if err != nil {
		return err
	}
	if b[0] != '\r' || b[1] != '\n' {
		return fmt.Errorf("%s does not end with a line break", what)
	}
	return nil
}

type header struct {
	version                                               string
	software                                              string
	softwareVersion                                       string
	fileTime                                              string
	printerName                                           string
	printerType                                           string
	profileName                                           string
	aaLevel                                               uint16
	greyLevel                                             uint16
	blurLevel                                             uint16
	smallPreview                                          []byte
	bigPreview                                            []byte
	layerCount                                            int32
	resX, resY                                            uint16
	mirrorX                                               bool
	mirrorY                                               bool
	sizeX, sizeY                                          float32
	sizeZ                                                 float32
	layerHeight                                           float32
	exposure                                              float32
	delayMode                                             bool
	turnOff                                               float32
	bottomBeforeLift, bottomAfterLift, bottomAfterRetract float32
	beforeLift, afterLift, afterRetract                   float32
	bottomExposure                                        float32
	bottomLayers                                          int32
	bottomLift, lift, bottomRetract, retract              [2][2]float32
	bottomPWM, pwm                                        uint16
	advanceMode                                           bool
	printTime                                             int32
	volume, weight, price                                 float32
	priceUnit                                             string
	offset                                                int32
	greyScale                                             bool
	transitionLayers                                      uint16
}

func readHeader(r *reader) (*header, error) {
	h := &header{}
	var err error
	if h.version, err = r.text(4); err != nil {
		return nil, err
	}
	m, err := r.bytes(8)
	if err != nil {
		return nil, err
	}
	if [8]byte(m) != magic {
		return nil, errors.New("not a .goo file (wrong magic bytes)")
	}
	for _, f := range []struct {
		dst *string
		n   int
	}{
		{&h.software, 32}, {&h.softwareVersion, 24}, {&h.fileTime, 24},
		{&h.printerName, 32}, {&h.printerType, 32}, {&h.profileName, 32},
	} {
		if *f.dst, err = r.text(f.n); err != nil {
			return nil, err
		}
	}
	for _, f := range []struct {
		dst *uint16
	}{{&h.aaLevel}, {&h.greyLevel}, {&h.blurLevel}} {
		if *f.dst, err = r.u16(); err != nil {
			return nil, err
		}
	}
	if h.smallPreview, err = r.bytes(smallPreview * smallPreview * 2); err != nil {
		return nil, err
	}
	if err = r.crlf("the small preview"); err != nil {
		return nil, err
	}
	if h.bigPreview, err = r.bytes(bigPreview * bigPreview * 2); err != nil {
		return nil, err
	}
	if err = r.crlf("the big preview"); err != nil {
		return nil, err
	}
	if h.layerCount, err = r.i32(); err != nil {
		return nil, err
	}
	if h.resX, err = r.u16(); err != nil {
		return nil, err
	}
	if h.resY, err = r.u16(); err != nil {
		return nil, err
	}
	if h.mirrorX, err = r.flag(); err != nil {
		return nil, err
	}
	if h.mirrorY, err = r.flag(); err != nil {
		return nil, err
	}
	for _, f := range []*float32{&h.sizeX, &h.sizeY, &h.sizeZ, &h.layerHeight, &h.exposure} {
		if *f, err = r.f32(); err != nil {
			return nil, err
		}
	}
	if h.delayMode, err = r.flag(); err != nil {
		return nil, err
	}
	for _, f := range []*float32{
		&h.turnOff,
		&h.bottomBeforeLift, &h.bottomAfterLift, &h.bottomAfterRetract,
		&h.beforeLift, &h.afterLift, &h.afterRetract,
		&h.bottomExposure,
	} {
		if *f, err = r.f32(); err != nil {
			return nil, err
		}
	}
	if h.bottomLayers, err = r.i32(); err != nil {
		return nil, err
	}
	// The header lists the four motions by stage: for each stage, bottom lift, lift, bottom
	// retract, retract.
	motions := []*[2][2]float32{&h.bottomLift, &h.lift, &h.bottomRetract, &h.retract}
	for stage := range 2 {
		for _, p := range motions {
			for j := range p[stage] {
				if p[stage][j], err = r.f32(); err != nil {
					return nil, err
				}
			}
		}
	}
	if h.bottomPWM, err = r.u16(); err != nil {
		return nil, err
	}
	if h.pwm, err = r.u16(); err != nil {
		return nil, err
	}
	if h.advanceMode, err = r.flag(); err != nil {
		return nil, err
	}
	if h.printTime, err = r.i32(); err != nil {
		return nil, err
	}
	for _, f := range []*float32{&h.volume, &h.weight, &h.price} {
		if *f, err = r.f32(); err != nil {
			return nil, err
		}
	}
	if h.priceUnit, err = r.text(8); err != nil {
		return nil, err
	}
	if h.offset, err = r.i32(); err != nil {
		return nil, err
	}
	if h.greyScale, err = r.flag(); err != nil {
		return nil, err
	}
	if h.transitionLayers, err = r.u16(); err != nil {
		return nil, err
	}
	return h, nil
}

func (r *reader) flag() (bool, error) {
	b, err := r.u8()
	return b != 0, err
}

// pairs reads two (distance, speed) pairs: one per stage.
func (r *reader) pairs(p *[2][2]float32) error {
	var err error
	for i := range p {
		for j := range p[i] {
			if p[i][j], err = r.f32(); err != nil {
				return err
			}
		}
	}
	return nil
}

type layerDef struct {
	pause                               uint16
	pauseZ, z, exposure, turnOff        float32
	beforeLift, afterLift, afterRetract float32
	lift, retract                       [2][2]float32
	pwm                                 uint16
}

func readLayerDef(r *reader) (layerDef, error) {
	var d layerDef
	var err error
	if d.pause, err = r.u16(); err != nil {
		return d, err
	}
	for _, f := range []*float32{
		&d.pauseZ, &d.z, &d.exposure, &d.turnOff,
		&d.beforeLift, &d.afterLift, &d.afterRetract,
	} {
		if *f, err = r.f32(); err != nil {
			return d, err
		}
	}
	if err = r.pairs(&d.lift); err != nil {
		return d, err
	}
	if err = r.pairs(&d.retract); err != nil {
		return d, err
	}
	if d.pwm, err = r.u16(); err != nil {
		return d, err
	}
	return d, r.crlf("a layer definition")
}

func same(a, b [2][2]float32) bool {
	for i := range a {
		for j := range a[i] {
			if math.Abs(float64(a[i][j]-b[i][j])) > 1e-3 {
				return false
			}
		}
	}
	return true
}

func near(a, b float32) bool { return math.Abs(float64(a-b)) <= 1e-3 }

// decode expands one layer image. With pix == nil it only counts the pixels.
// The data is 0x55, runs, and a checksum byte. A run starts with a byte whose top two bits
// give the kind (00 black, 11 white, 01 grey with the value after it, 10 a small step from the
// previous value) and whose bits 5–4 give how many length bytes follow.
func decode(data []byte, pix []byte) (int, error) {
	if len(data) < 2 || data[0] != 0x55 {
		return 0, errors.New("image data does not start with 0x55")
	}
	body := data[1 : len(data)-1]
	var sum uint8
	for _, b := range body {
		sum += b
	}
	if ^sum != data[len(data)-1] {
		return 0, errors.New("checksum does not match")
	}
	total := 0
	var prev uint8
	for i := 0; i < len(body); {
		b0 := body[i]
		i++
		kind, l := b0>>6, (b0>>4)&3
		var v uint8
		var n int
		if kind == 2 {
			if l&1 == 1 {
				if i >= len(body) {
					return 0, errors.New("image data ends in the middle of a run")
				}
				n = int(body[i])
				i++
			} else {
				n = 1
			}
			if l < 2 {
				v = prev + (b0 & 0xF)
			} else {
				v = prev - (b0 & 0xF)
			}
		} else {
			switch kind {
			case 0:
				v = 0
			case 3:
				v = 255
			default:
				if i >= len(body) {
					return 0, errors.New("image data ends in the middle of a run")
				}
				v = body[i]
				i++
			}
			var hi uint64
			for k := uint8(0); k < l; k++ {
				if i >= len(body) {
					return 0, errors.New("image data ends in the middle of a run")
				}
				hi = hi<<8 | uint64(body[i])
				i++
			}
			n = int(hi<<4 | uint64(b0&0xF))
		}
		if pix != nil {
			if total+n > len(pix) {
				return 0, fmt.Errorf("more than %d pixels", len(pix))
			}
			seg := pix[total : total+n]
			if n > 0 {
				seg[0] = v
				for k := 1; k < len(seg); k *= 2 {
					copy(seg[k:], seg[:k])
				}
			}
		}
		total += n
		prev = v
	}
	return total, nil
}

type layerStats struct {
	lit, grey int
	sum       uint64
	x0, x1    int
	y0, y1    int
}

func scan(pix []byte, w, h int, cell int, grid []byte, cw int) layerStats {
	st := layerStats{x0: w, y0: h, x1: -1, y1: -1}
	for y := 0; y < h; y++ {
		row := pix[y*w : (y+1)*w]
		var grow []byte
		if grid != nil {
			grow = grid[y/cell*cw : (y/cell+1)*cw]
		}
		for x, v := range row {
			if v == 0 {
				continue
			}
			st.lit++
			st.sum += uint64(v)
			if v != 255 {
				st.grey++
			}
			if x < st.x0 {
				st.x0 = x
			}
			if x > st.x1 {
				st.x1 = x
			}
			if y < st.y0 {
				st.y0 = y
			}
			if y > st.y1 {
				st.y1 = y
			}
			if grow != nil {
				grow[x/cell] = 1
			}
		}
	}
	return st
}

// island is a part of a layer that stands on nothing in the layer below.
type island struct {
	layer int
	x, y  float64 // mm from the left and top edge of the image
	area  float64 // mm²
}

// islands finds the parts of cur (cells of about cellMM) that have no cell of prev under them.
func islands(layer int, cur, prev []byte, cw, ch int, cellMM float64) []island {
	var found []island
	seen := make([]byte, len(cur))
	stack := make([]int, 0, 1024)
	stands := func(i int) bool {
		x, y := i%cw, i/cw
		for dy := -1; dy <= 1; dy++ {
			yy := y + dy
			if yy < 0 || yy >= ch {
				continue
			}
			for dx := -1; dx <= 1; dx++ {
				xx := x + dx
				if xx >= 0 && xx < cw && prev[yy*cw+xx] != 0 {
					return true
				}
			}
		}
		return false
	}
	for i := range cur {
		if cur[i] == 0 || seen[i] != 0 {
			continue
		}
		// Flood the part; it is an island when no cell of it stands on the layer below.
		held, cells, sx, sy := false, 0, 0, 0
		stack = append(stack[:0], i)
		seen[i] = 1
		for len(stack) > 0 {
			c := stack[len(stack)-1]
			stack = stack[:len(stack)-1]
			cells++
			sx += c % cw
			sy += c / cw
			if !held && stands(c) {
				held = true
			}
			x, y := c%cw, c/cw
			for dy := -1; dy <= 1; dy++ {
				yy := y + dy
				if yy < 0 || yy >= ch {
					continue
				}
				for dx := -1; dx <= 1; dx++ {
					xx := x + dx
					if xx < 0 || xx >= cw {
						continue
					}
					n := yy*cw + xx
					if cur[n] != 0 && seen[n] == 0 {
						seen[n] = 1
						stack = append(stack, n)
					}
				}
			}
		}
		area := float64(cells) * cellMM * cellMM
		if !held && area >= 0.03 {
			found = append(found, island{
				layer: layer,
				x:     (float64(sx)/float64(cells) + 0.5) * cellMM,
				y:     (float64(sy)/float64(cells) + 0.5) * cellMM,
				area:  area,
			})
		}
	}
	return found
}

type report struct {
	failed int
}

func (rep *report) check(name string, ok bool, detail string) {
	mark := "PASS"
	if !ok {
		mark = "FAIL"
		rep.failed++
	}
	if detail == "" {
		fmt.Printf("%s %s\n", mark, name)
	} else {
		fmt.Printf("%s %s: %s\n", mark, name, detail)
	}
}

func (rep *report) fail(detail string) {
	rep.failed++
	fmt.Printf("FAIL %s\n", detail)
}

func duration(seconds int32) string {
	s := int64(seconds)
	if s < 60 {
		return fmt.Sprintf("%d s", s)
	}
	if s < 3600 {
		return fmt.Sprintf("%d min", s/60)
	}
	return fmt.Sprintf("%d h %02d min", s/3600, (s%3600)/60)
}

func motion(p [2][2]float32) string {
	return fmt.Sprintf("%.1f mm @ %.0f, then %.1f mm @ %.0f mm/min", p[0][0], p[0][1], p[1][0], p[1][1])
}

func run(path string, wantIslands bool, wantLayer int, pngPath string) error {
	f, err := os.Open(path)
	if err != nil {
		return err
	}
	defer f.Close()
	r := &reader{r: bufio.NewReaderSize(f, 1<<20)}
	rep := &report{}

	h, err := readHeader(r)
	if err != nil {
		return err
	}
	w, hgt := int(h.resX), int(h.resY)
	pixelX, pixelY := float64(h.sizeX)/float64(w), float64(h.sizeY)/float64(hgt)
	pixelArea := pixelX * pixelY

	fmt.Printf("printer  %s (profile %q)\n", h.printerName, h.profileName)
	fmt.Printf("software %s %s, written %s\n", h.software, h.softwareVersion, h.fileTime)
	fmt.Printf("screen   %d × %d px, %.2f × %.2f × %.2f mm, pixel %.1f × %.1f µm, mirror %s\n",
		w, hgt, h.sizeX, h.sizeY, h.sizeZ, pixelX*1000, pixelY*1000, mirror(h))
	fmt.Printf("layers   %d × %.3f mm (%.2f mm), exposure %.2f s, bottom %d × %.2f s, %d transition layers\n",
		h.layerCount, h.layerHeight, float64(h.layerCount)*float64(h.layerHeight),
		h.exposure, h.bottomLayers, h.bottomExposure, h.transitionLayers)
	fmt.Printf("motion   bottom lift %s; lift %s\n", motion(h.bottomLift), motion(h.lift))
	fmt.Printf("light    PWM %d, anti-aliasing level %d, grey level %d, 8-bit grey %v\n",
		h.pwm, h.aaLevel, h.greyLevel, h.greyScale)
	fmt.Printf("resin    %.2f ml, %.1f g, about %s\n", h.volume/1000, h.weight, duration(h.printTime))
	fmt.Println()

	rep.check("magic and version", len(h.version) == 4 && h.version[0] == 'V', h.version)
	rep.check("header size", h.offset == headerSize && r.pos == headerSize,
		fmt.Sprintf("field %d, %d bytes read", h.offset, r.pos))
	rep.check("screen and layer height", w > 0 && hgt > 0 && h.layerHeight > 0 && h.sizeX > 0 && h.sizeY > 0, "")
	rep.check("layer count", h.layerCount > 0, fmt.Sprintf("%d", h.layerCount))
	rep.check("printer and profile are named", h.printerName != "" && h.profileName != "", "")
	rep.check("previews are not blank", nonZero(h.smallPreview) && nonZero(h.bigPreview), "")
	rep.check("print time", h.printTime > 0, duration(h.printTime))

	pix := make([]byte, w*hgt)
	cell := 1
	var cw, ch int
	var prev, cur []byte
	if wantIslands {
		// Cells of about 0.1 mm: small enough to see a real island, big enough to stay quick.
		cell = int(math.Round(0.1 / math.Min(pixelX, pixelY)))
		if cell < 1 {
			cell = 1
		}
		cw, ch = (w+cell-1)/cell, (hgt+cell-1)/cell
		prev, cur = make([]byte, cw*ch), make([]byte, cw*ch)
	}
	cellMM := math.Min(pixelX, pixelY) * float64(cell)

	var (
		volume     float64
		maxArea    float64
		maxLayer   int
		empty      int
		firstEmpty = -1
		lastEmpty  = -1
		badZ       int
		badExp     int
		badMotion  int
		badPWM     int
		badData    int
		found      []island
		exposures  []float32
	)
	for i := int32(0); i < h.layerCount; i++ {
		def, err := readLayerDef(r)
		if err != nil {
			return fmt.Errorf("layer %d: %w", i, err)
		}
		size, err := r.i32()
		if err != nil {
			return fmt.Errorf("layer %d: %w", i, err)
		}
		if size < 2 {
			rep.fail(fmt.Sprintf("layer %d: image data is %d bytes", i, size))
			return nil
		}
		data, err := r.bytes(int(size))
		if err != nil {
			return fmt.Errorf("layer %d: %w", i, err)
		}
		if err := r.crlf("layer image data"); err != nil {
			return fmt.Errorf("layer %d: %w", i, err)
		}

		bottom := i < h.bottomLayers
		if !near(def.z, float32(i+1)*h.layerHeight) {
			if badZ < 3 {
				rep.fail(fmt.Sprintf("layer %d: top at %.4f mm, expected %.4f", i, def.z, float32(i+1)*h.layerHeight))
			}
			badZ++
		}
		want := h.exposure
		if bottom {
			want = h.bottomExposure
		} else if t := i - h.bottomLayers; t < int32(h.transitionLayers) {
			step := (h.bottomExposure - h.exposure) / float32(h.transitionLayers)
			want = h.bottomExposure - step*float32(t+1)
		}
		if !near(def.exposure, want) {
			if badExp < 3 {
				rep.fail(fmt.Sprintf("layer %d: exposure %.3f s, expected %.3f", i, def.exposure, want))
			}
			badExp++
		}
		if int32(len(exposures)) < h.bottomLayers+int32(h.transitionLayers)+1 {
			exposures = append(exposures, def.exposure)
		}
		wantLift, wantRetract := h.lift, h.retract
		wantBefore, wantAfter, wantRetractWait := h.beforeLift, h.afterLift, h.afterRetract
		if bottom {
			wantLift, wantRetract = h.bottomLift, h.bottomRetract
			wantBefore, wantAfter, wantRetractWait = h.bottomBeforeLift, h.bottomAfterLift, h.bottomAfterRetract
		}
		if !same(def.lift, wantLift) || !same(def.retract, wantRetract) ||
			!near(def.beforeLift, wantBefore) || !near(def.afterLift, wantAfter) || !near(def.afterRetract, wantRetractWait) {
			if badMotion < 3 {
				rep.fail(fmt.Sprintf("layer %d: lift, retract or waits differ from the header", i))
			}
			badMotion++
		}
		if def.pwm == 0 || def.pwm > 255 {
			if badPWM < 3 {
				rep.fail(fmt.Sprintf("layer %d: light power %d", i, def.pwm))
			}
			badPWM++
		}

		n, err := decode(data, pix)
		if err != nil {
			if badData < 3 {
				rep.fail(fmt.Sprintf("layer %d: %v", i, err))
			}
			badData++
			continue
		}
		if n != w*hgt {
			if badData < 3 {
				rep.fail(fmt.Sprintf("layer %d: %d pixels, expected %d", i, n, w*hgt))
			}
			badData++
			continue
		}
		if wantIslands {
			for k := range cur {
				cur[k] = 0
			}
		}
		var grid []byte
		if wantIslands {
			grid = cur
		}
		st := scan(pix, w, hgt, cell, grid, cw)
		area := float64(st.lit) * pixelArea
		volume += float64(st.sum) / 255 * pixelArea * float64(h.layerHeight)
		if area > maxArea {
			maxArea, maxLayer = area, int(i)
		}
		if st.lit == 0 {
			empty++
			if firstEmpty < 0 {
				firstEmpty = int(i)
			}
			lastEmpty = int(i)
		}
		if wantIslands && i > 0 {
			found = append(found, islands(int(i), cur, prev, cw, ch, cellMM)...)
		}
		if wantIslands {
			prev, cur = cur, prev
		}
		if int(i) == wantLayer {
			fmt.Printf("layer %d: %d lit pixels (%d grey), x %d..%d, y %d..%d\n",
				i, st.lit, st.grey, st.x0, st.x1, st.y0, st.y1)
			if pngPath != "" {
				img := image.NewGray(image.Rect(0, 0, w, hgt))
				copy(img.Pix, pix)
				out, err := os.Create(pngPath)
				if err != nil {
					return err
				}
				if err := png.Encode(out, img); err != nil {
					out.Close()
					return err
				}
				out.Close()
				fmt.Printf("wrote %s\n", pngPath)
			}
		}
	}

	rep.check("every layer has its definition and image data", badData == 0, "")
	rep.check("layer tops rise by the layer height", badZ == 0, "")
	rep.check("exposure follows the profile", badExp == 0, exposureList(exposures))
	rep.check("lift, retract and waits follow the header", badMotion == 0, "")
	rep.check("light power is set on every layer", badPWM == 0, "")
	rep.check("the first layer prints something", firstEmpty != 0,
		fmt.Sprintf("%d empty layers in all, first %d, last %d", empty, firstEmpty, lastEmpty))
	rep.check("no empty layer in between", empty == 0 || (firstEmpty == 0 && lastEmpty == int(h.layerCount)-1), "")
	want := float64(h.volume)
	got := volume
	rep.check("resin volume in the header matches the pixels",
		want > 0 && math.Abs(got-want)/want <= 0.02,
		fmt.Sprintf("header %.3f ml, pixels %.3f ml", want/1000, got/1000))

	end, err := r.bytes(len(ending))
	if err != nil {
		return fmt.Errorf("the file ends before its closing mark: %w", err)
	}
	rest, _ := io.ReadAll(r.r)
	rep.check("closing mark and end of file", [11]byte(end) == ending && len(rest) == 0,
		fmt.Sprintf("%d bytes after the last layer", len(rest)+len(end)))

	if wantIslands {
		total := 0.0
		for _, is := range found {
			total += is.area
		}
		detail := fmt.Sprintf("%d layers", h.layerCount)
		for k, is := range found {
			if k == 5 {
				detail += ", …"
				break
			}
			detail += fmt.Sprintf("; layer %d at x %.1f y %.1f mm, %.2f mm²", is.layer, is.x, is.y, is.area)
		}
		rep.check("every part of a layer stands on the layer below", len(found) == 0, detail)
		if len(found) > 0 {
			fmt.Printf("     %d parts in mid-air, %.2f mm² in all\n", len(found), total)
		}
	}
	fmt.Printf("largest layer %.1f mm² (%.1f %% of the plate) at layer %d\n",
		maxArea, 100*maxArea/(float64(h.sizeX)*float64(h.sizeY)), maxLayer)

	if rep.failed == 0 {
		fmt.Println("RESULT ok")
	} else {
		fmt.Printf("RESULT %d checks failed\n", rep.failed)
	}
	return nil
}

func nonZero(b []byte) bool {
	for _, v := range b {
		if v != 0 {
			return true
		}
	}
	return false
}

func mirror(h *header) string {
	switch {
	case h.mirrorX && h.mirrorY:
		return "X and Y"
	case h.mirrorX:
		return "X"
	case h.mirrorY:
		return "Y"
	}
	return "none"
}

func exposureList(v []float32) string {
	s := ""
	for i, e := range v {
		if i > 0 {
			s += " → "
		}
		s += fmt.Sprintf("%.2f", e)
	}
	return s + " s"
}

func main() {
	wantIslands := flag.Bool("islands", false, "also check that every part of a layer stands on the layer below")
	wantLayer := flag.Int("layer", -1, "print the lit pixels of this layer (0 is the first)")
	pngPath := flag.String("png", "", "write the layer given with -layer to this PNG file")
	flag.Usage = func() {
		fmt.Fprintln(os.Stderr, "usage: goocheck [-islands] [-layer N] [-png out.png] file.goo")
		flag.PrintDefaults()
	}
	flag.Parse()
	if flag.NArg() != 1 {
		flag.Usage()
		os.Exit(2)
	}
	if err := run(flag.Arg(0), *wantIslands, *wantLayer, *pngPath); err != nil {
		fmt.Fprintln(os.Stderr, "goocheck:", err)
		os.Exit(1)
	}
}
