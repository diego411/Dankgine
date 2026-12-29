const DEMOS = [
    {
        id: 'mixed-sizes',
        title: 'Mixed sizes',
        description: 'Bodies with radii from 8 to 40. Pick one up and throw it.',
    },
    {
        id: 'picture',
        title: 'Hidden picture',
        description: '2,100 bodies pour in and settle into a word. This works because the engine is deterministic: the same pour always ends in the same pile, so it is known in advance which body needs which color. Drag to stir.',
    },
    {
        id: 'tumbler',
        title: 'Tumbler',
        description: 'Gravity follows your mouse. Move it around the stage to tip the pile over and mix the two layers.',
    },
    {
        id: 'attractor',
        title: 'Attractor',
        description: 'No global gravity. Every body orbits one point, and the inner ones get around faster, so the colors wind up into spiral arms. Hold and drag to pull the disk apart, let go to see it recover.',
    },
    {
        id: 'billiards',
        title: 'Billiards',
        description: 'A table without gravity. The line is your cue: hold the mouse behind the white ball and click to shoot it the other way. The longer the line, the harder the shot.',
    },
    {
        id: 'stress',
        title: 'Stress test',
        description: '5,000 bodies. Switch the collision search to compare the time the engine needs per frame.',
    },
]

const WORLD_SIZE = 600
// Room around the container for the gravity marker
const MARGIN = 16
const FRAME_MS = 16

const element = id => document.getElementById(id)
const canvas = element('canvas')
const context = canvas.getContext('2d')

let current
let demo
// Corners of a rectangular stage, empty for the round one
let table = []
// Visible part of the world
let view
let paused = false
let engineMs = 0

function load(id) {
    current = DEMOS.find(entry => entry.id === id) ?? DEMOS[0]
    for (const link of element('demos').children) {
        if (link.hash === `#${current.id}`) link.setAttribute('aria-current', 'page')
        else link.removeAttribute('aria-current')
    }
    element('title').textContent = current.title
    element('description').textContent = current.description
    restart()
}

function restart() {
    demo?.free()
    demo = wasm_bindgen.Demo.create(current.id, broadPhase())
    table = demo.table()
    const [left, top, right, bottom] = table.length ? table : [0, 0, WORLD_SIZE, WORLD_SIZE]
    view = {
        x: left - MARGIN,
        y: top - MARGIN,
        width: right - left + 2 * MARGIN,
        height: bottom - top + 2 * MARGIN,
    }
    canvas.style.aspectRatio = `${view.width} / ${view.height}`
    engineMs = 0
    setPaused(false)
}

function broadPhase() {
    return document.querySelector('input[name=broad-phase]:checked').value
}

function switchBroadPhase() {
    // The picture only works if the whole pour uses the same broad phase
    if (current.id === 'picture') restart()
    demo.set_broad_phase(broadPhase())
    engineMs = 0
}

function setPaused(value) {
    paused = value
    element('pause').textContent = paused ? 'Resume' : 'Pause'
}

function step() {
    const start = performance.now()
    demo.step()
    const elapsed = performance.now() - start
    engineMs = engineMs ? engineMs + (elapsed - engineMs) * 0.1 : elapsed
    return elapsed
}

function draw() {
    const pixels = Math.round(canvas.clientWidth * devicePixelRatio)
    const scale = pixels / view.width
    const height = Math.round(view.height * scale)
    if (canvas.width !== pixels || canvas.height !== height) {
        canvas.width = pixels
        canvas.height = height
    }
    context.setTransform(scale, 0, 0, scale, -view.x * scale, -view.y * scale)
    context.clearRect(view.x, view.y, view.width, view.height)

    const center = WORLD_SIZE / 2
    context.fillStyle = '#14252e'
    context.beginPath()
    if (table.length) context.rect(table[0], table[1], table[2] - table[0], table[3] - table[1])
    else context.arc(center, center, center, 0, Math.PI * 2)
    context.fill()

    // One path per color is a lot faster than one per body
    const bodies = demo.bodies()
    const paths = new Map()
    for (let i = 0; i < bodies.length; i += 4) {
        const color = bodies[i + 3]
        let path = paths.get(color)
        if (!path) paths.set(color, path = new Path2D())
        path.moveTo(bodies[i] + bodies[i + 2], bodies[i + 1])
        path.arc(bodies[i], bodies[i + 1], bodies[i + 2], 0, Math.PI * 2)
    }
    for (const [color, path] of paths) {
        context.fillStyle = `#${color.toString(16).padStart(6, '0')}`
        context.fill(path)
    }

    drawGravityMarker(center)
    drawAimLine()

    element('bodies').textContent = (bodies.length / 4).toLocaleString('en')
    element('time').textContent = `${engineMs.toFixed(1)} ms`
}

function drawGravityMarker(center) {
    const [x, y] = demo.gravity()
    if (x === 0 && y === 0) return
    context.save()
    context.translate(center, center)
    context.rotate(Math.atan2(y, x))
    context.fillStyle = '#b8431a'
    context.beginPath()
    context.moveTo(center + 14, 0)
    context.lineTo(center + 3, -8)
    context.lineTo(center + 3, 8)
    context.fill()
    context.restore()
}

function drawAimLine() {
    const line = demo.aim_line()
    if (line.length === 0) return
    context.strokeStyle = '#e8e4d9'
    context.lineWidth = 2
    context.beginPath()
    context.moveTo(line[0], line[1])
    context.lineTo(line[2], line[3])
    context.stroke()
}

let lastTime = 0
let pending = 0

function frame(time) {
    // Run at the same speed on every display, and slow down rather than pile
    // up work when the engine can't keep up.
    pending = Math.min(pending + time - lastTime, 2 * FRAME_MS)
    lastTime = time
    while (pending >= FRAME_MS) {
        pending -= FRAME_MS
        // Leave the browser time to react if a single step takes too long
        if (!paused && step() > FRAME_MS) pending = 0
    }
    draw()
    requestAnimationFrame(frame)
}

function toWorld(event) {
    const bounds = canvas.getBoundingClientRect()
    const scale = view.width / bounds.width
    return [(event.clientX - bounds.left) * scale + view.x, (event.clientY - bounds.top) * scale + view.y]
}

async function main() {
    for (const { id, title } of DEMOS) {
        const link = document.createElement('a')
        link.href = `#${id}`
        link.textContent = title
        element('demos').append(link)
    }

    const wasm = Uint8Array.from(atob(element('wasm').textContent), char => char.charCodeAt(0))
    await wasm_bindgen({ module_or_path: wasm })

    canvas.addEventListener('pointerdown', event => {
        canvas.setPointerCapture(event.pointerId)
        demo.hover(...toWorld(event))
        demo.press(...toWorld(event))
    })
    canvas.addEventListener('pointermove', event => {
        demo.hover(...toWorld(event))
        if (canvas.hasPointerCapture(event.pointerId)) demo.drag(...toWorld(event))
    })
    canvas.addEventListener('lostpointercapture', () => demo.release())
    canvas.addEventListener('pointerleave', () => demo.leave())

    element('pause').addEventListener('click', () => setPaused(!paused))
    element('step').addEventListener('click', () => {
        setPaused(true)
        step()
    })
    element('restart').addEventListener('click', restart)
    element('broad-phase').addEventListener('change', switchBroadPhase)
    addEventListener('hashchange', () => load(location.hash.slice(1)))

    load(location.hash.slice(1))
    requestAnimationFrame(frame)
}

main()
